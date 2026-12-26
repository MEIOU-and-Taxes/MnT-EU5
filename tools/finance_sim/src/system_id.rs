use crate::analysis::simulate_deterministic;
use crate::model::{age_for_year, build_archetype_env, lerp_env};
use crate::params::Params;
use crate::save_parser::SaveSnapshot;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SystemIdReport {
    pub n_market_rows: usize,
    pub price_target_k: f64,
    pub price_target_stock_w: f64,
    pub price_r2: f64,
    pub price_mae_pct: f64,
    pub pm_adopt_slope: f64,
    pub pm_adopt_shift: f64,
    pub pm_share_of_demand: f64,
    pub bank_capex_drain_mo: f64,
    pub bank_non_staking_margin_mo: f64,
}

/// Grey-box System Identification on CALIBRATION saves ONLY (zero leakage from holdout commits!):
/// 1. Fits EU5's `ratio_max` target-price curve `impact = clamp(k * (D_net - S_eff) / max(D_net, S_eff), -0.33, 3.0)`
///    across all non-trivial markets in calibration saves.
/// 2. Fits the 3 dynamic black-box parameters `(pm_adopt_slope, bank_capex_drain_mo, price_target_k_dyn)` jointly
///    on the Calibration trajectories (`Control 1600/1650/1800` + `Rework 1600/1650/1750/1800`) via coordinate search.
pub fn identify_engine_curves(cal_snaps: &[SaveSnapshot], params: &mut Params) -> SystemIdReport {
    // 1. Direct static market-row fit for `(price_target_k, price_target_stock_w)` using EU5 `ratio_max`
    let mut rows: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut sum_bldg = 0.0f64;
    let mut sum_raw = 0.0f64;
    for s in cal_snaps {
        for m in &s.markets {
            // Exclude heavily distorted staked-injection transient markets when fitting vanilla price slope
            if m.demand_net > 0.30 && m.supply > 0.10 && m.liq_offset < 0.5 {
                rows.push((m.supply, m.demand_net, m.stockpile, m.impact));
            }
            sum_bldg += m.building_demand;
            sum_raw += m.raw_demand;
        }
    }

    let eval_price = |k: f64, sw: f64| -> (f64, f64) {
        let mut sse = 0.0;
        let mut sae = 0.0;
        for &(sup, dem, stk, imp) in &rows {
            let s_eff = sup + sw * stk;
            let denom = dem.max(s_eff).max(0.10);
            let pred = (k * (dem - s_eff) / denom).clamp(-0.33, 3.0);
            let e = pred - imp;
            sse += e * e;
            sae += e.abs();
        }
        (sse, sae / rows.len().max(1) as f64)
    };

    let mut best_k = 1.15f64;
    let mut best_sw = 0.01f64;
    let mut best_sse = f64::INFINITY;
    for ik in 5..=30 {
        let k = ik as f64 * 0.08;
        for isw in 0..=15 {
            let sw = isw as f64 * 0.01;
            let (sse, _) = eval_price(k, sw);
            if sse < best_sse {
                best_sse = sse;
                best_k = k;
                best_sw = sw;
            }
        }
    }
    let mean_imp = rows.iter().map(|r| r.3).sum::<f64>() / rows.len().max(1) as f64;
    let sst: f64 = rows.iter().map(|r| (r.3 - mean_imp).powi(2)).sum();
    let price_r2 = if sst > 1e-9 { 1.0 - best_sse / sst } else { 0.0 };
    let (_, price_mae) = eval_price(best_k, best_sw);

    params.engine_id.price_target_k = best_k;
    params.engine_id.price_target_stock_w = best_sw;
    params.engine_id.pm_share_of_demand = (sum_bldg / sum_raw.max(1.0)).clamp(0.25, 0.85);

    // 2. Trajectory system identification on CALIBRATION runs ONLY (ctrl_1500 -> ctrl_1600/1650/1800 & rework_1600/1650/1800)
    let by_lbl = |name: &str| cal_snaps.iter().find(|s| s.label == name);
    if let (
        Some(s_c1500),
        Some(s_c1600),
        Some(s_c1650),
        Some(s_c1800),
        Some(s_r1600),
        Some(s_r1650),
        Some(s_r1800),
    ) = (
        by_lbl("ctrl_1500"),
        by_lbl("ctrl_1600"),
        by_lbl("ctrl_1650"),
        by_lbl("ctrl_1800"),
        by_lbl("rework_1600"),
        by_lbl("rework_1650"),
        by_lbl("rework_1800"),
    ) {
        let legs: &[(&str, &SaveSnapshot, &SaveSnapshot, &SaveSnapshot)] = &[
            ("5c070de4", s_c1500, s_c1600, s_c1600),
            ("5c070de4", s_c1500, s_c1650, s_c1650),
            ("5c070de4", s_c1650, s_c1800, s_c1800),
            ("4e1b68fc", s_c1500, s_c1600, s_r1600),
            ("4e1b68fc", s_c1500, s_c1650, s_r1650),
            ("4e1b68fc", s_c1650, s_c1800, s_r1800),
        ];

        let eval_traj = |cand: &Params| -> f64 {
            let mut loss = 0.0;
            for &(preset, start_s, macro_s, target_s) in legs {
                let mut p_run = cand.clone();
                let _ = p_run.apply_commit_preset(preset);
                let mut p_ctrl = cand.clone();
                let _ = p_ctrl.apply_commit_preset("5c070de4");
                let (age0, pe0) = age_for_year(start_s.year);
                let (age1, pe1) = age_for_year(target_s.year);
                let months = ((target_s.year - start_s.year) * 12) as usize;
                let (env0, st0) = build_archetype_env(start_s, &p_ctrl, age0, pe0);
                let (env1, _) = build_archetype_env(macro_s, &p_ctrl, age1, pe1);
                let (_, hist) = simulate_deterministic(
                    &st0,
                    &p_run,
                    |t| lerp_env(&env0, &env1, (t + 1) as f64 / months as f64),
                    months,
                );
                let obs = hist.last().unwrap();
                let err_p = (obs.credit_impact_pct - target_s.summary.credit_impact_weighted_pct) / 5.0;
                let err_k = ((obs.total_bank_staked.max(500.0) / target_s.summary.total_bank_staked.max(500.0)).ln()) / 0.65;
                loss += err_p * err_p + 0.6 * err_k * err_k;
            }
            loss
        };

        let mut best_p = params.clone();
        let mut best_l = eval_traj(&best_p);
        let tune_keys: &[(&str, f64, f64)] = &[
            ("engine_id.price_target_k", 0.70, 2.20),
            ("engine_id.pm_adopt_slope", 0.05, 0.85),
            ("engine_id.pm_adopt_shift", -1.20, 1.20),
            ("engine_id.bank_capex_drain_mo", 0.0005, 0.025),
            ("engine_id.bank_non_staking_margin_mo", -0.005, 0.005),
            ("engine_id.trade_arb_strength", 0.0, 0.60),
        ];
        let mut step_frac = 0.20;
        for _ in 0..10 {
            let mut improved = false;
            for &(k, lo, hi) in tune_keys {
                let cur = best_p.get_key(k).unwrap();
                let d = (hi - lo) * step_frac;
                for dir in [-1.0, 1.0] {
                    let nv = (cur + dir * d).clamp(lo, hi);
                    let mut cp = best_p.clone();
                    let _ = cp.set_key(k, nv);
                    let l = eval_traj(&cp);
                    if l < best_l - 1e-6 {
                        best_l = l;
                        best_p = cp;
                        improved = true;
                    }
                }
            }
            if !improved {
                step_frac *= 0.5;
            }
        }
        *params = best_p;
    }

    SystemIdReport {
        n_market_rows: rows.len(),
        price_target_k: params.engine_id.price_target_k,
        price_target_stock_w: params.engine_id.price_target_stock_w,
        price_r2,
        price_mae_pct: price_mae * 100.0,
        pm_adopt_slope: params.engine_id.pm_adopt_slope,
        pm_adopt_shift: params.engine_id.pm_adopt_shift,
        pm_share_of_demand: params.engine_id.pm_share_of_demand,
        bank_capex_drain_mo: params.engine_id.bank_capex_drain_mo,
        bank_non_staking_margin_mo: params.engine_id.bank_non_staking_margin_mo,
    }
}
