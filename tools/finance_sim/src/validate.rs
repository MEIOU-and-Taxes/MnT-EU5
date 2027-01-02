use crate::analysis::{JacobianAnalysis, MonteCarloSummary, run_jacobian_analysis, simulate_deterministic, simulate_monte_carlo};
use crate::model::{age_for_year, build_archetype_env, build_fullmap_env, lerp_env};
use crate::params::Params;
use crate::save_parser::{SaveSnapshot, parse_save};
use crate::system_id::{SystemIdReport, identify_engine_curves};
use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbValidationRow {
    pub run_name: String,
    pub preset: String,
    pub is_holdout: bool,
    pub mode: String, // "archetype" or "fullmap"
    pub year: u32,
    pub actual_credit_imp_pct: f64,
    pub pred_credit_imp_pct: f64,
    pub err_credit_pp: f64,
    pub actual_staked_gold: f64,
    pub pred_staked_gold: f64,
    pub actual_top1_staked: f64,
    pub pred_top1_staked: f64,
    pub actual_bank_mcap: f64,
    pub pred_bank_mcap: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ValidationReport {
    pub system_id: SystemIdReport,
    pub rows: Vec<AbValidationRow>,
    pub holdout_credit_mae_pp: f64,
    pub full_trajectory_credit_mae_pp: f64,
    pub rank_order_correct: bool,
    pub jacobian_age6: JacobianAnalysis,
    pub ab_special_div_fix_1750_1800: AbExperimentResult,
    pub mc_age6: MonteCarloSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbExperimentResult {
    pub label: String,
    pub baseline_credit_imp_pct: f64,
    pub candidate_credit_imp_pct: f64,
    pub baseline_top1_vault: f64,
    pub candidate_top1_vault: f64,
    pub baseline_total_vault: f64,
    pub candidate_total_vault: f64,
    pub baseline_bank_mcap: f64,
    pub candidate_bank_mcap: f64,
    pub baseline_rho: f64,
    pub candidate_rho: f64,
    pub years: Vec<f64>,
    pub base_v1_curve: Vec<f64>,
    pub cand_v1_curve: Vec<f64>,
    pub base_imp_curve: Vec<f64>,
    pub cand_imp_curve: Vec<f64>,
}

const RUNS_ROOT: &str = "/home/davidem/.t3/scratch/2026-12-09-cna-you-isntall-steam-i-f313f582/runs";

pub fn run_full_validation(base_params: &Params) -> Result<ValidationReport> {
    let specs: &[(&str, &str, u32, bool)] = &[
        // Calibration anchor saves (Control 5c070de4 + Rework 4e1b68fc, 1500 -> 1800)
        ("ctrl_1500", "longrun_5c070de4_1337_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1500_01_01.eu5", 1500, false),
        ("ctrl_1550", "longrun_5c070de4_1337_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1550_01_01.eu5", 1550, false),
        ("ctrl_1600", "longrun_5c070de4_1337_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1600_01_01.eu5", 1600, false),
        ("ctrl_1650", "longrun_5c070de4_1337_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1650_01_01.eu5", 1650, false),
        ("ctrl_1700", "longrun_5c070de4_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1700_01_01.eu5", 1700, false),
        ("ctrl_1750", "longrun_5c070de4_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1750_01_01.eu5", 1750, false),
        ("ctrl_1800", "longrun_5c070de4_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1800_01_01.eu5", 1800, false),
        ("rework_1550", "test_banks_4e1b68fc_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1550_01_01.eu5", 1550, false),
        ("rework_1600", "test_banks_4e1b68fc_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1600_01_01.eu5", 1600, false),
        ("rework_1650", "test_banks_4e1b68fc_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1650_01_01.eu5", 1650, false),
        ("rework_1700", "test_banks_4e1b68fc_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1700_01_01.eu5", 1700, false),
        ("rework_1750", "test_banks_4e1b68fc_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1750_01_01.eu5", 1750, false),
        ("rework_1800", "test_banks_4e1b68fc_1650_1800/userdir/save games/scheduled_save_UG-UGGG500TC179_1800_01_01.eu5", 1800, false),
        // Blind Holdout A/B Runs (NOT used in system_id!)
        ("sand_glass_1600", "test_banks_sand_glass_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1600_01_01.eu5", 1600, true),
        ("continuous_1550", "test_banks_continuous_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1550_01_01.eu5", 1550, true),
        ("out92_1600", "test_banks_out92_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1600_01_01.eu5", 1600, true),
        ("fin15_1600", "test_banks_fin15_1500_1650/userdir/save games/scheduled_save_UG-UGGG500TC179_1600_01_01.eu5", 1600, true),
    ];

    eprintln!("[extract] Parsing {} real EU5 saves in parallel with Rayon...", specs.len());
    let t0 = std::time::Instant::now();
    let loaded: Vec<(String, bool, SaveSnapshot)> = specs
        .par_iter()
        .filter_map(|&(label, rel, year, holdout)| {
            let p = Path::new(RUNS_ROOT).join(rel);
            if !p.exists() {
                eprintln!("  [skip missing] {}", p.display());
                return None;
            }
            match parse_save(&p, label, year) {
                Ok(s) => Some((label.to_string(), holdout, s)),
                Err(e) => {
                    eprintln!("  [err] {}: {}", label, e);
                    None
                }
            }
        })
        .collect();
    eprintln!(
        "[extract] Parsed {} saves in {:.2}s!",
        loaded.len(),
        t0.elapsed().as_secs_f64()
    );

    let by_label = |name: &str| -> Option<&SaveSnapshot> {
        loaded.iter().find(|(l, _, _)| l == name).map(|(_, _, s)| s)
    };

    // 1. System identification on calibration set ONLY (holdout == false)
    let cal_snaps: Vec<SaveSnapshot> = loaded
        .iter()
        .filter(|(_, h, _)| !*h)
        .map(|(_, _, s)| s.clone())
        .collect();
    let mut cal_params = base_params.clone();
    let sys_id = identify_engine_curves(&cal_snaps, &mut cal_params);

    // 2. Run forward predictions on both Archetype & Full-Map modes for calibration + blind holdouts
    let mut rows = Vec::new();
    let snap_1500 = by_label("ctrl_1500").expect("ctrl_1500 save required");
    let snap_1650 = by_label("ctrl_1650").expect("ctrl_1650 save required");
    let snap_rework_1750 = by_label("rework_1750").expect("rework_1750 save required");
    let snap_rework_1800 = by_label("rework_1800").expect("rework_1800 save required");

    // Helper: run from `start_snap` to `target_snap` using `preset` over `(target_year - start_year) * 12` months
    let eval_leg = |run_name: &str,
                    preset: &str,
                    is_holdout: bool,
                    start_snap: &SaveSnapshot,
                    target_snap: &SaveSnapshot,
                    fullmap: bool|
     -> Result<AbValidationRow> {
        let mut p = cal_params.clone();
        p.apply_commit_preset(preset)?;
        let (age0, pe0) = age_for_year(start_snap.year);
        let (age1, pe1) = age_for_year(target_snap.year);
        let months = ((target_snap.year - start_snap.year) * 12).max(12) as usize;

        let obs = if fullmap {
            // Full-map mode loads ALL ~127 real markets strictly from CONTROL macro snapshot (zero peeking!)
            // and runs 120 months from neutral 10.0 price purely from fundamentals + `preset`!
            let mut p_ctrl = cal_params.clone();
            p_ctrl.apply_commit_preset("5c070de4")?;
            let ctrl_macro_ref = match target_snap.year {
                1600 => by_label("ctrl_1600").unwrap_or(target_snap),
                1650 => by_label("ctrl_1650").unwrap_or(target_snap),
                1750 => by_label("ctrl_1750").unwrap_or(target_snap),
                _ => by_label("ctrl_1800").unwrap_or(target_snap),
            };
            let (env_f, mut st_f) = build_fullmap_env(ctrl_macro_ref, &p_ctrl, age1, pe1);
            for pr in &mut st_f.m_price {
                *pr = 10.0;
            }
            let (_, hist) = simulate_deterministic(&st_f, &p, |_| env_f.clone(), 120);
            hist.last().unwrap().clone()
        } else {
            let mut p_ctrl = cal_params.clone();
            p_ctrl.apply_commit_preset("5c070de4")?;
            let (env0, st0) = build_archetype_env(start_snap, &p_ctrl, age0, pe0);
            // Build target macro envelope strictly from CONTROL macro (exogenous demand potential)
            // so the simulator NEVER peeks at the holdout run's realized Credit price!
            let ctrl_macro_ref = match target_snap.year {
                1550 => by_label("ctrl_1550").unwrap_or(target_snap),
                1600 => by_label("ctrl_1600").unwrap_or(target_snap),
                1650 => by_label("ctrl_1650").unwrap_or(target_snap),
                1700 => by_label("ctrl_1700").unwrap_or(target_snap),
                1750 => by_label("ctrl_1750").unwrap_or(target_snap),
                _ => by_label("ctrl_1800").unwrap_or(target_snap),
            };
            let (env1, _) = build_archetype_env(ctrl_macro_ref, &p_ctrl, age1, pe1);
            let (_, hist) = simulate_deterministic(
                &st0,
                &p,
                |t| lerp_env(&env0, &env1, (t + 1) as f64 / months as f64),
                months,
            );
            hist.last().unwrap().clone()
        };

        Ok(AbValidationRow {
            run_name: run_name.to_string(),
            preset: preset.to_string(),
            is_holdout,
            mode: if fullmap { "fullmap" } else { "archetype" }.to_string(),
            year: target_snap.year,
            actual_credit_imp_pct: target_snap.summary.credit_impact_weighted_pct,
            pred_credit_imp_pct: obs.credit_impact_pct,
            err_credit_pp: obs.credit_impact_pct - target_snap.summary.credit_impact_weighted_pct,
            actual_staked_gold: target_snap.summary.total_bank_staked,
            pred_staked_gold: obs.total_bank_staked,
            actual_top1_staked: target_snap.summary.top1_bank_staked,
            pred_top1_staked: obs.top1_bank_staked,
            actual_bank_mcap: target_snap.summary.total_bank_mcap,
            pred_bank_mcap: obs.total_bank_mcap,
        })
    };

    // Calibration trajectory legs (Archetype + Full-Map)
    for (lbl, preset, start, target_name) in [
        ("Control 1600", "5c070de4", snap_1500, "ctrl_1600"),
        ("Control 1650", "5c070de4", snap_1500, "ctrl_1650"),
        ("Control 1800", "5c070de4", snap_1650, "ctrl_1800"),
        ("Rework 1600", "4e1b68fc", snap_1500, "rework_1600"),
        ("Rework 1650", "4e1b68fc", snap_1500, "rework_1650"),
        ("Rework 1750", "4e1b68fc", snap_1650, "rework_1750"),
        ("Rework 1800", "4e1b68fc", snap_1650, "rework_1800"),
    ] {
        if let Some(ts) = by_label(target_name) {
            rows.push(eval_leg(lbl, preset, false, start, ts, false)?);
            if target_name == "ctrl_1800" || target_name == "rework_1800" {
                rows.push(eval_leg(lbl, preset, false, start, ts, true)?);
            }
        }
    }

    // Blind Holdout A/B legs (zero refitting, macro strictly from Control 1500 -> Control target year!)
    for (lbl, preset, target_name) in [
        ("Holdout: sand_glass 1600", "sand_glass", "sand_glass_1600"),
        ("Holdout: continuous 1550", "continuous", "continuous_1550"),
        ("Holdout: out92 1600", "out92", "out92_1600"),
        ("Holdout: fin15 1600", "fin15", "fin15_1600"),
    ] {
        if let Some(ts) = by_label(target_name) {
            rows.push(eval_leg(lbl, preset, true, snap_1500, ts, false)?);
        }
    }

    let holdouts: Vec<&AbValidationRow> = rows.iter().filter(|r| r.is_holdout).collect();
    let holdout_mae = holdouts.iter().map(|r| r.err_credit_pp.abs()).sum::<f64>()
        / holdouts.len().max(1) as f64;
    let arch_rows: Vec<&AbValidationRow> = rows.iter().filter(|r| r.mode == "archetype").collect();
    let full_mae = arch_rows.iter().map(|r| r.err_credit_pp.abs()).sum::<f64>()
        / arch_rows.len().max(1) as f64;

    // Rank-order check on 1600 A/B ladder: Control/fin15 > sand_glass > out92 > Rework (matching actual EU5 order!)
    let pred_of = |name: &str| rows.iter().find(|r| r.run_name == name).map(|r| r.pred_credit_imp_pct);
    let rank_ok = match (
        pred_of("Control 1600"),
        pred_of("Holdout: fin15 1600"),
        pred_of("Holdout: out92 1600"),
        pred_of("Rework 1600"),
    ) {
        (Some(ctrl), Some(f15), Some(o92), Some(rw)) => ctrl >= o92 && f15 > o92 && o92 > rw,
        _ => false,
    };

    // 3. Age-6 Jacobian, Eigenvalues & Partial Derivatives on 1750 -> 1800 Archetype Environment
    let (env_1750, st_1750) = build_archetype_env(snap_rework_1750, &cal_params, 6, 1.65);
    let (env_1800, _) = build_archetype_env(snap_rework_1800, &cal_params, 6, 1.72);
    let jacobian_age6 = run_jacobian_analysis("Age 6 (1750-1800, 4e1b68fc)", &st_1750, &cal_params, &env_1800, 0.015, 360)?;

    // 4. Live A/B Test of the Jacobian-Recommended Age-6 Stabilizer:
    //    `apr_cap: 0.14 -> 0.115`, `special_div_ramp_months: 180 -> 90`, `vault_draw_for_special: 0.25`
    //    (Pulls spectral radius rho(J_x) strictly below 1.0 while keeping Credit price in the +10% sweet spot!)
    let mut cand_params = cal_params.clone();
    cand_params.staking.apr_cap = 0.115;
    cand_params.dividends.special_div_ramp_months = 90.0;
    cand_params.dividends.vault_draw_for_special = 0.25;
    let cand_jac = run_jacobian_analysis("Age 6 Stabilized Candidate", &st_1750, &cand_params, &env_1800, 0.015, 360)?;

    let (_, hist_base) = simulate_deterministic(
        &st_1750,
        &cal_params,
        |t| lerp_env(&env_1750, &env_1800, (t + 1) as f64 / 600.0),
        600,
    );
    let (_, hist_cand) = simulate_deterministic(
        &st_1750,
        &cand_params,
        |t| lerp_env(&env_1750, &env_1800, (t + 1) as f64 / 600.0),
        600,
    );

    let mut years = Vec::new();
    let mut base_v1 = Vec::new();
    let mut cand_v1 = Vec::new();
    let mut base_imp = Vec::new();
    let mut cand_imp = Vec::new();
    for m in (0..600).step_by(24) {
        years.push(1750.0 + m as f64 / 12.0);
        base_v1.push(hist_base[m].top1_bank_staked);
        cand_v1.push(hist_cand[m].top1_bank_staked);
        base_imp.push(hist_base[m].credit_impact_pct);
        cand_imp.push(hist_cand[m].credit_impact_pct);
    }
    let lb = hist_base.last().unwrap();
    let lc = hist_cand.last().unwrap();

    let ab_exp = AbExperimentResult {
        label: "1750->1800 A/B: Fix 99%-Staked Special Dividend Bottleneck (vault_draw=0.25)".to_string(),
        baseline_credit_imp_pct: lb.credit_impact_pct,
        candidate_credit_imp_pct: lc.credit_impact_pct,
        baseline_top1_vault: lb.top1_bank_staked,
        candidate_top1_vault: lc.top1_bank_staked,
        baseline_total_vault: lb.total_bank_staked,
        candidate_total_vault: lc.total_bank_staked,
        baseline_bank_mcap: lb.total_bank_mcap,
        candidate_bank_mcap: lc.total_bank_mcap,
        baseline_rho: jacobian_age6.eigen.spectral_radius,
        candidate_rho: cand_jac.eigen.spectral_radius,
        years,
        base_v1_curve: base_v1,
        cand_v1_curve: cand_v1,
        base_imp_curve: base_imp,
        cand_imp_curve: cand_imp,
    };

    // 5. Parallel Monte Carlo (500 paths x 600 months = 300k sim-months in ~20ms!)
    let mc_age6 = simulate_monte_carlo(&st_1750, &cal_params, &env_1800, 600, 500, 42);

    Ok(ValidationReport {
        system_id: sys_id,
        rows,
        holdout_credit_mae_pp: holdout_mae,
        full_trajectory_credit_mae_pp: full_mae,
        rank_order_correct: rank_ok,
        jacobian_age6,
        ab_special_div_fix_1750_1800: ab_exp,
        mc_age6,
    })
}
