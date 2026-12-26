use crate::analysis::{
    JacobianAnalysis, MonteCarloSummary, run_jacobian_analysis, simulate_deterministic, simulate_monte_carlo,
};
use crate::bank_lifecycle_sim::{BankLifecycleReport, run_bank_lifecycle_microsim};
use crate::benchmarks::{CANONICAL_AGES, build_benchmark_age};
use crate::charter_sim::{CharterSimReport, run_charter_microsim};
use crate::dual::Dual64;
use crate::mod_reader::{ModExtractionReport, load_params_from_mod};
use crate::model::{SimParams, step};
use crate::orderbook_sim::{OrderbookSimReport, run_orderbook_microsim};
use crate::params::Params;
use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgeHealthRow {
    pub age: u8,
    pub name: String,
    pub credit_imp_pct: f64,
    pub credit_corridor: (f64, f64),
    pub credit_ok: bool,
    pub sd_eff_ratio: f64, // (native_supply + staked_supply) / raw_demand
    pub sd_net_ratio: f64, // native_supply / net_demand
    pub sd_ok: bool,
    pub avg_rate_pct: f64,
    pub avg_util_pct: f64,
    pub total_staked_gold: f64,
    pub top1_staked_gold: f64,
    pub bank_bourse_share_pct: f64,
    pub bourse_share_ok: bool,
    pub spectral_radius: f64,
    pub stable_ok: bool,
    pub dominant_mode: String,
    pub mc_survival_pct: f64,
    pub mc_ok: bool,
    pub top_lever: String,
    pub top_lever_dp_pp: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubsystemCheck {
    pub subsystem: String, // "Orderbook", "Direct Loans", "State Bank", "Charters"
    pub name: String,
    pub metric: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThermostatCheck {
    pub name: String,
    pub deriv_value: f64,
    pub expected_sign: String,
    pub passed: bool,
    pub explanation: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StressScenarioRow {
    pub name: String,
    pub age: u8,
    pub credit_imp_pct: f64,
    pub avg_rate_pct: f64,
    pub top1_vault_ratio_to_base: f64,
    pub passed: bool,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CiSuiteReport {
    pub mod_extraction: Option<ModExtractionReport>,
    pub sanity_errors: Vec<String>,
    pub ages: Vec<AgeHealthRow>,
    pub thermostat: Vec<ThermostatCheck>,
    pub stress_tests: Vec<StressScenarioRow>,
    pub subsystem_checks: Vec<SubsystemCheck>,
    pub orderbook_sim: OrderbookSimReport,
    pub lifecycle_sim: BankLifecycleReport,
    pub charter_sim: CharterSimReport,
    pub age6_jacobian: JacobianAnalysis,
    pub age6_mc: MonteCarloSummary,
    pub all_passed: bool,
    pub elapsed_ms: f64,
}

/// Pure Zero-Save CI/CD Balance & Stability Evaluator across ALL 6 Ages!
/// Reads live constants directly from `--mod-root` (or `params.toml`), evaluates Ages 1..6 equilibria,
/// exact Dual64 Jacobian eigenvalues, negative-feedback thermostat partial derivatives, and 4 stress tests.
pub fn run_zero_save_ci_suite(
    mod_root: Option<&Path>,
    base_params: &Params,
    max_rho: f64,
    overrides: &[(String, f64)],
) -> Result<CiSuiteReport> {
    let t0 = std::time::Instant::now();
    let (mut params, mod_ext) = if let Some(root) = mod_root {
        let (p, rep) = load_params_from_mod(root, base_params)?;
        (p, Some(rep))
    } else {
        (base_params.clone(), None)
    };
    for (k, v) in overrides {
        params.set_key(k, *v)?;
    }

    // --- 1. Static Parameter Sanity Bounds ---
    let mut sanity_errors = Vec::new();
    if params.staking.denom_base <= 100.0 {
        sanity_errors.push(format!("staking.denom_base ({}) <= 100 risks infinite Credit supply", params.staking.denom_base));
    }
    if params.staking.rate_elast_min > params.staking.rate_elast_max {
        sanity_errors.push(format!(
            "staking.rate_elast_min ({}) > rate_elast_max ({})",
            params.staking.rate_elast_min, params.staking.rate_elast_max
        ));
    }
    if params.staking.apr_cap <= 0.0 || params.staking.apr_cap > 0.30 {
        sanity_errors.push(format!("staking.apr_cap ({:.3}) outside safe (0, 0.30] range", params.staking.apr_cap));
    }
    if params.financing_pm.output_mult <= 0.40 || params.financing_pm.output_mult > 1.25 {
        sanity_errors.push(format!("financing_pm.output_mult ({:.3}) outside safe (0.40, 1.25]", params.financing_pm.output_mult));
    }
    if params.dividends.base_payout_ratio < 0.0 || params.dividends.base_payout_ratio > 0.95 {
        sanity_errors.push(format!("dividends.base_payout_ratio ({:.2}) out of [0, 0.95]", params.dividends.base_payout_ratio));
    }

    // --- 2. Evaluate ALL 6 AGES in parallel with Rayon! ---
    let age_results: Vec<(AgeHealthRow, JacobianAnalysis, MonteCarloSummary)> = CANONICAL_AGES
        .par_iter()
        .map(|spec| {
            let (env, st0) = build_benchmark_age(spec, &params);
            let jac = run_jacobian_analysis(spec.name, &st0, &params, &env, 0.015, 360)
                .expect("jacobian failed");
            let mc = simulate_monte_carlo(&st0, &params, &env, 360, 200, 100 + spec.age as u64);

            let imp = jac.eq_obs.credit_impact_pct;
            let credit_ok = imp >= spec.credit_imp_min_pct && imp <= spec.credit_imp_max_pct;
            let sd_eff = (jac.eq_obs.credit_native_supply + jac.eq_obs.credit_staked_supply)
                / jac.eq_obs.credit_raw_demand.max(0.01);
            let sd_net = jac.eq_obs.credit_sd_ratio;
            let (sd_lo, sd_hi) = if spec.age <= 2 { (0.50, 1.50) } else { (0.65, 1.40) };
            let sd_ok = sd_eff >= sd_lo && sd_eff <= sd_hi;
            let share = jac.eq_obs.bank_bourse_share_pct;
            let bourse_ok = share <= spec.max_bank_bourse_share_pct;
            let rho = jac.eigen.spectral_radius;
            let stable_ok = rho <= max_rho;
            let mc_ok = mc.bank_survival_pct >= 80.0 || spec.age == 1;

            let dom = jac
                .eigen
                .dominant_mode_weights
                .first()
                .map(|(n, w)| format!("{} ({:.2})", n, w))
                .unwrap_or_else(|| "none".to_string());
            let (top_lever, top_dp) = jac
                .sensitivities
                .first()
                .map(|s| (s.param.clone(), s.d_credit_price_pct_per_10pct))
                .unwrap_or_else(|| ("none".to_string(), 0.0));

            let row = AgeHealthRow {
                age: spec.age,
                name: spec.name.to_string(),
                credit_imp_pct: imp,
                credit_corridor: (spec.credit_imp_min_pct, spec.credit_imp_max_pct),
                credit_ok,
                sd_eff_ratio: sd_eff,
                sd_net_ratio: sd_net,
                sd_ok,
                avg_rate_pct: jac.eq_obs.avg_market_rate_pct,
                avg_util_pct: jac.eq_obs.avg_utilization_pct,
                total_staked_gold: jac.eq_obs.total_bank_staked,
                top1_staked_gold: jac.eq_obs.top1_bank_staked,
                bank_bourse_share_pct: share,
                bourse_share_ok: bourse_ok,
                spectral_radius: rho,
                stable_ok,
                dominant_mode: dom,
                mc_survival_pct: mc.bank_survival_pct,
                mc_ok,
                top_lever,
                top_lever_dp_pp: top_dp,
            };
            (row, jac, mc)
        })
        .collect();

    let ages: Vec<AgeHealthRow> = age_results.iter().map(|(r, _, _)| r.clone()).collect();
    let age6_jacobian = age_results.last().unwrap().1.clone();
    let age6_mc = age_results.last().unwrap().2.clone();

    // --- 3. Exact Dual64 Negative-Feedback Thermostat Sign Verification (Age 4 Active Non-Saturated Hub) ---
    // Evaluated in an active, non-saturated tight hub (Age 4 Reformation) where staking liquidity is below
    // the 90% neg-demand cap so both fractional-reserve stretching and staking liquidity channels fire cleanly.
    let (env4, st4) = build_benchmark_age(&CANONICAL_AGES[3], &params);
    let (env6, st6) = build_benchmark_age(&CANONICAL_AGES[5], &params);
    let sp_dual = SimParams::<Dual64>::from_params(&params);
    let ones = vec![1.0; env4.markets.len()];

    // Check A: Higher Hub 0 interest rate EMA -> stretches fractional-reserve elasticity -> lowers next-tick price (`dp_0 / dr_ema_0 < 0`)
    let mut sd_rate = st4.lift_dual();
    sd_rate.m_rate_ema[0] = Dual64::variable(0.11);
    let (next_r, _) = step(&sd_rate, &sp_dual, &env4, 0.015, &ones);
    let dp_dr = next_r.m_price[0].deriv;

    // Check B: Higher Hub 0 Credit price -> lower PM demand -> damped price feedback (`0 < dp_{t+1}/dp_t < 1`)
    let mut sd_p = st4.lift_dual();
    sd_p.m_price[0] = Dual64::variable(12.0);
    let (next_p, _) = step(&sd_p, &sp_dual, &env4, 0.015, &ones);
    let dp_dp = next_p.m_price[0].deriv;

    // Check C: Higher Top-1 Bank Vault -> lowers Hub 0 price (`dp_0 / dVault_0 < 0`, liquidity supply works!)
    let mut sd_v = st4.lift_dual();
    sd_v.b_vault[0] = Dual64::variable(st4.b_vault[0]);
    let (next_v, _) = step(&sd_v, &sp_dual, &env4, 0.015, &ones);
    let dp_dv = next_v.m_price[0].deriv * 10_000.0; // per +10k vault

    // Check D: Higher PM output_mult raises equilibrium Credit price (`dp* / d(output_mult) > 0`)
    let pm_sens = age6_jacobian
        .sensitivities
        .iter()
        .find(|s| s.param == "financing_pm.output_mult")
        .map(|s| s.d_credit_price_pct_per_10pct)
        .unwrap_or(0.0);

    let thermostat = vec![
        ThermostatCheck {
            name: "Rate-Elastic Reserve Thermostat (dp / dr_ema < 0)".to_string(),
            deriv_value: dp_dr,
            expected_sign: "< 0".to_string(),
            passed: dp_dr < -1e-4,
            explanation: "Higher local Credit rate stretches fractional reserves, pushing Credit price down".to_string(),
        },
        ThermostatCheck {
            name: "Price Self-Damping (dp_{t+1} / dp_t < 1.0)".to_string(),
            deriv_value: dp_dp,
            expected_sign: "< 1.0".to_string(),
            passed: dp_dp > 0.0 && dp_dp < 0.995,
            explanation: "Price shocks decay back toward equilibrium via Financed PM elasticity".to_string(),
        },
        ThermostatCheck {
            name: "Bank Staking Liquidity Channel (dp / dVault < 0)".to_string(),
            deriv_value: dp_dv,
            expected_sign: "< 0".to_string(),
            passed: dp_dv < -1e-3,
            explanation: "More staked bank gold lowers local Credit price (per +10k vault)".to_string(),
        },
        ThermostatCheck {
            name: "Financed PM Demand Coupling (dp* / dOutputMult > 0)".to_string(),
            deriv_value: pm_sens,
            expected_sign: "> 0".to_string(),
            passed: pm_sens > 0.1,
            explanation: "Buffing Financed PM output raises Credit demand & equilibrium price".to_string(),
        },
    ];

    // --- 4. Four Deterministic Stress Regimes (Zero Saves Needed!) ---
    let (_, base_hist) = simulate_deterministic(&st6, &params, |_| env6.clone(), 240);
    let base_v1 = base_hist.last().unwrap().top1_bank_staked.max(1.0);

    // Stress 1: Great War / Sovereign Default Wave (3.5x crisis risk + 1.5x loan demand for 5 yrs)
    let mut env_war = env6.clone();
    for m in &mut env_war.markets {
        m.ongoing_crisis_rate *= 3.5;
        m.slump_hazard_rate *= 3.0;
        m.bank_run_rate *= 4.0;
        m.base_other_demand *= 1.5;
    }
    let (_, war_hist) = simulate_deterministic(&st6, &params, |_| env_war.clone(), 120);
    let war_obs = war_hist.last().unwrap();
    let war_ratio = war_obs.top1_bank_staked / base_v1;

    // Stress 2: Liquidity Glut (2.5x bank capital, 0.5x PM demand) — checks no permanent -33% collapse / subprime self-correction
    let mut env_glut = env6.clone();
    for m in &mut env_glut.markets {
        m.potential_pm_demand *= 0.50;
    }
    let mut st_glut = st6.clone();
    for v in &mut st_glut.b_vault {
        *v *= 2.5;
    }
    let (_, glut_hist) = simulate_deterministic(&st_glut, &params, |_| env_glut.clone(), 180);
    let glut_obs = glut_hist.last().unwrap();

    // Stress 3: Credit Crunch (0.4x native Credit supply, 1.4x demand) — checks rate-elastic stretch caps runaway prices
    let mut env_crunch = env6.clone();
    for m in &mut env_crunch.markets {
        m.native_supply *= 0.45;
        m.potential_pm_demand *= 1.35;
    }
    let (_, crunch_hist) = simulate_deterministic(&st6, &params, |_| env_crunch.clone(), 180);
    let crunch_obs = crunch_hist.last().unwrap();

    // Stress 4: Prolonged Peace Boom (0.2x crisis risk for 30 yrs) — checks Top-1 bank doesn't explode 10x!
    let mut env_peace = env6.clone();
    for m in &mut env_peace.markets {
        m.ongoing_crisis_rate *= 0.20;
        m.slump_hazard_rate *= 0.20;
        m.bank_run_rate = 0.0;
    }
    let (_, peace_hist) = simulate_deterministic(&st6, &params, |_| env_peace.clone(), 360);
    let peace_obs = peace_hist.last().unwrap();
    let peace_ratio = peace_obs.top1_bank_staked / st6.b_vault[0].max(1.0);

    let stress_tests = vec![
        StressScenarioRow {
            name: "Great War & Default Wave (10y)".to_string(),
            age: 6,
            credit_imp_pct: war_obs.credit_impact_pct,
            avg_rate_pct: war_obs.avg_market_rate_pct,
            top1_vault_ratio_to_base: war_ratio,
            passed: war_ratio > 0.15 && war_ratio < 1.05 && war_obs.avg_market_rate_pct > 7.0,
            note: "Vault bleeds meaningfully in crisis without instant wipeout; rates tighten".to_string(),
        },
        StressScenarioRow {
            name: "Liquidity Glut (2.5x Vault, -50% PM)".to_string(),
            age: 6,
            credit_imp_pct: glut_obs.credit_impact_pct,
            avg_rate_pct: glut_obs.avg_market_rate_pct,
            top1_vault_ratio_to_base: glut_obs.top1_bank_staked / base_v1,
            passed: glut_obs.credit_impact_pct > -31.0,
            note: "Rate-elastic contraction & AI ratio throttle prevent hard -33% floor lock".to_string(),
        },
        StressScenarioRow {
            name: "Severe Credit Crunch (-55% Supply)".to_string(),
            age: 6,
            credit_imp_pct: crunch_obs.credit_impact_pct,
            avg_rate_pct: crunch_obs.avg_market_rate_pct,
            top1_vault_ratio_to_base: crunch_obs.top1_bank_staked / base_v1,
            passed: crunch_obs.credit_impact_pct < 120.0 && crunch_obs.avg_market_rate_pct < 45.0,
            note: "Fractional-reserve stretch + PM elasticity absorb crunch without runaway blowoff".to_string(),
        },
        StressScenarioRow {
            name: "30-Year Peace Boom (0.2x Crises)".to_string(),
            age: 6,
            credit_imp_pct: peace_obs.credit_impact_pct,
            avg_rate_pct: peace_obs.avg_market_rate_pct,
            top1_vault_ratio_to_base: peace_ratio,
            passed: peace_ratio < 5.0,
            note: "Even with near-zero crises, dividends + price compression prevent >5x 30y explosion".to_string(),
        },
    ];

    // --- 5. REAL Multi-Agent Micro-Simulators (Orderbook, Bank Lifecycle, Charters) run in parallel! ---
    let (orderbook_sim, (lifecycle_sim, charter_sim)) = rayon::join(
        || run_orderbook_microsim(&params, 120, 2026),
        || {
            rayon::join(
                || run_bank_lifecycle_microsim(&params, 150, 2027),
                || run_charter_microsim(&params, 50, 2028),
            )
        },
    );

    let subsystem_checks = vec![
        SubsystemCheck {
            subsystem: "Orderbook Sim".to_string(),
            name: "Live Median Bid-Ask Spread & 2-Sided Book".to_string(),
            metric: format!(
                "med {:.2}% (p90 {:.1}%), 2-sided {:.0}%",
                orderbook_sim.median_spread_pct, orderbook_sim.p90_spread_pct, orderbook_sim.two_sided_book_pct
            ),
            passed: orderbook_sim.spread_ok,
            detail: "120-month x 5-stock x 24-investor discrete matching simulation".to_string(),
        },
        SubsystemCheck {
            subsystem: "Orderbook Sim".to_string(),
            name: "Book Depth Balance (Bid vs Ask Skew)".to_string(),
            metric: format!(
                "bid share {:.1}% | turnover {:.0}%/yr ({} fills)",
                orderbook_sim.avg_book_bid_share_pct, orderbook_sim.annual_turnover_pct, orderbook_sim.total_fills
            ),
            passed: orderbook_sim.balance_ok && orderbook_sim.liquidity_ok,
            detail: "Detects one-sided ask dumps, bid walls, or frozen illiquid books".to_string(),
        },
        SubsystemCheck {
            subsystem: "Orderbook Sim".to_string(),
            name: "Fair-Value Tracking & Zero-Leak Invariants".to_string(),
            metric: format!(
                "MAE {:.1}% | crossed {} | shareErr {} | goldErr {:.1e}",
                orderbook_sim.fair_value_tracking_mae_pct,
                orderbook_sim.crossed_book_violations,
                orderbook_sim.share_conservation_violations,
                orderbook_sim.max_gold_conservation_err
            ),
            passed: orderbook_sim.tracking_ok && orderbook_sim.invariants_ok,
            detail: "Verifies tape tracks DCF+NAV and exact escrow/share conservation".to_string(),
        },
        SubsystemCheck {
            subsystem: "Bank Lifecycle".to_string(),
            name: "150y Private vs State Bank Population".to_string(),
            metric: format!(
                "{} Priv / {} State ({:.0}% SB) | bailout {:.0}% ({}B/{}M)",
                lifecycle_sim.final_private_banks,
                lifecycle_sim.final_state_banks,
                lifecycle_sim.state_bank_share_pct,
                lifecycle_sim.realized_bailout_share_pct,
                lifecycle_sim.total_bailouts,
                lifecycle_sim.total_mergers
            ),
            passed: lifecycle_sim.private_survival_ok && lifecycle_sim.state_share_ok,
            detail: "Emergent population flow with live >=1500g rival merger eligibility".to_string(),
        },
        SubsystemCheck {
            subsystem: "Direct Loans".to_string(),
            name: "Sovereign Loan Undercut & Net Margin".to_string(),
            metric: format!(
                "avg {:.2}% | +{:.0}bps vs opp | -{:.0}bps vs estate",
                lifecycle_sim.avg_direct_loan_offer_pct,
                lifecycle_sim.avg_bank_loan_margin_bps,
                lifecycle_sim.avg_estate_undercut_bps
            ),
            passed: lifecycle_sim.loan_margin_ok,
            detail: "Dynamic loan pricing across 150y bank population".to_string(),
        },
        SubsystemCheck {
            subsystem: "Charters Sim".to_string(),
            name: "50y Deficit Coverage & Hostile Leakage".to_string(),
            metric: format!(
                "deficit cov {:.0}% | avg {:.1}/realm | hostile {:.1}%",
                charter_sim.deficit_realm_coverage_pct,
                charter_sim.avg_charters_per_realm,
                charter_sim.hostile_charter_leakage_pct
            ),
            passed: charter_sim.coverage_ok && charter_sim.hostile_ok,
            detail: "30-realm x 12-bank multi-agent diplomacy simulation".to_string(),
        },
        SubsystemCheck {
            subsystem: "Charters Sim".to_string(),
            name: "Human Player Charter Spam Rate".to_string(),
            metric: format!(
                "{:.1} offers/decade (native_ai_blocked={:.0})",
                charter_sim.human_offers_per_decade, params.charters.native_ai_offer_blocked
            ),
            passed: charter_sim.spam_ok,
            detail: "Catches diplomatic popup spam when native scripted_relations AI leaks".to_string(),
        },
    ];

    let all_ages_ok = ages.iter().all(|a| a.credit_ok && a.sd_ok && a.bourse_share_ok && a.stable_ok && a.mc_ok);
    let all_thermo_ok = thermostat.iter().all(|t| t.passed);
    let all_stress_ok = stress_tests.iter().all(|s| s.passed);
    let all_sub_ok = subsystem_checks.iter().all(|s| s.passed);
    let all_passed = sanity_errors.is_empty() && all_ages_ok && all_thermo_ok && all_stress_ok && all_sub_ok;

    Ok(CiSuiteReport {
        mod_extraction: mod_ext,
        sanity_errors,
        ages,
        thermostat,
        stress_tests,
        subsystem_checks,
        orderbook_sim,
        lifecycle_sim,
        charter_sim,
        age6_jacobian,
        age6_mc,
        all_passed,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
    })
}

pub fn format_markdown_summary(rep: &CiSuiteReport) -> String {
    let mut md = String::new();
    let badge = if rep.all_passed { "PASS" } else { "FAIL" };
    md.push_str(&format!(
        "## MnT-EU5 Financial Balance & Stability CI Gate: **{}** ({:.0} ms)\n\n",
        badge, rep.elapsed_ms
    ));
    if let Some(ref ext) = rep.mod_extraction {
        md.push_str(&format!(
            "- Extracted **{}** live constants directly from mod scripts (`{}`, `{}` Financed PMs, avg output `{:.4}`)\n\n",
            ext.extracted.len(),
            ext.mod_root,
            ext.financing_pm_count,
            ext.financing_pm_avg_output
        ));
    }
    if !rep.sanity_errors.is_empty() {
        md.push_str("### Parameter Sanity Failures\n");
        for e in &rep.sanity_errors {
            md.push_str(&format!("- {}\n", e));
        }
        md.push('\n');
    }
    md.push_str("### All-6-Age Equilibrium, S/D Ratio & Jacobian Stability\n");
    md.push_str("| Age | Credit Eq | S/D (Eff) | S/D (Net) | Rate | Bourse % | ρ(Jₓ) | MC Surv | Status |\n");
    md.push_str("|---|---:|---:|---:|---:|---:|---:|---:|:---:|\n");
    for a in &rep.ages {
        let ok = a.credit_ok && a.sd_ok && a.bourse_share_ok && a.stable_ok && a.mc_ok;
        md.push_str(&format!(
            "| {} | {:+.1}% | {:.2} | {:.2} | {:.1}% | {:.1}% | {:.4} | {:.0}% | {} |\n",
            a.name,
            a.credit_imp_pct,
            a.sd_eff_ratio,
            a.sd_net_ratio,
            a.avg_rate_pct,
            a.bank_bourse_share_pct,
            a.spectral_radius,
            a.mc_survival_pct,
            if ok { "PASS" } else { "FAIL" }
        ));
    }
    md.push_str("\n### Integrated Subsystems (Orderbook, Direct Loans, State Banks, Charters)\n");
    md.push_str("| Subsystem | Check | Metric | Status |\n");
    md.push_str("|---|---|---|:---:|\n");
    for s in &rep.subsystem_checks {
        md.push_str(&format!(
            "| {} | {} | `{}` | {} |\n",
            s.subsystem, s.name, s.metric, if s.passed { "PASS" } else { "FAIL" }
        ));
    }
    md.push_str("\n### Thermostat Partial-Derivative Signs\n");
    for t in &rep.thermostat {
        md.push_str(&format!(
            "- **{}** `{}`: `{:+.5}` (expected `{}`)\n",
            if t.passed { "PASS" } else { "FAIL" },
            t.name,
            t.deriv_value,
            t.expected_sign
        ));
    }
    md.push_str("\n### Stress Tests (Age 6)\n");
    for s in &rep.stress_tests {
        md.push_str(&format!(
            "- **{}** `{}`: Credit `{:+.1}%`, Rate `{:.1}%`, Vault× `{:.2}×`\n",
            if s.passed { "PASS" } else { "FAIL" },
            s.name,
            s.credit_imp_pct,
            s.avg_rate_pct,
            s.top1_vault_ratio_to_base
        ));
    }
    md
}

/// Self-contained HTML dashboard for the zero-save All-6-Age CI Stability & Balance Suite.
pub fn write_ci_dashboard(rep: &CiSuiteReport, out_path: &Path) -> Result<()> {
    let data_json = serde_json::to_string(rep)?;
    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: var(--font-sans, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif);
    color: var(--foreground, #e5e7eb);
    font-size: 12.5px;
    line-height: 1.45;
  }}
  .grid-kpi {{
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
    margin-bottom: 12px;
  }}
  .kpi {{
    background: var(--card, #18181b);
    border: 1px solid var(--border, #27272a);
    border-radius: var(--radius, 8px);
    padding: 12px 14px;
  }}
  .kpi-lbl {{ font-size: 10px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted-foreground, #a1a1aa); margin-bottom: 4px; }}
  .kpi-val {{ font-family: var(--font-mono, ui-monospace, monospace); font-size: 19px; font-weight: 700; }}
  .good {{ color: var(--success, #34d399); }}
  .warn {{ color: var(--warning, #fbbf24); }}
  .bad {{ color: var(--destructive, #f87171); }}
  .kpi-sub {{ font-size: 10.5px; color: var(--muted-foreground, #a1a1aa); margin-top: 3px; }}
  .card {{
    background: var(--card, #18181b);
    border: 1px solid var(--border, #27272a);
    border-radius: var(--radius, 8px);
    padding: 14px 16px;
    margin-bottom: 12px;
  }}
  .card h3 {{ font-size: 13px; font-weight: 600; margin-bottom: 3px; }}
  .card p.sub {{ font-size: 11px; color: var(--muted-foreground, #a1a1aa); margin-bottom: 10px; }}
  .grid-2 {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; margin-bottom: 12px; }}
  table {{ width: 100%; border-collapse: collapse; font-family: var(--font-mono, ui-monospace, monospace); font-size: 11px; }}
  th, td {{ padding: 5px 7px; text-align: right; border-bottom: 1px solid var(--border, #27272a); }}
  th {{ color: var(--muted-foreground, #a1a1aa); font-weight: 600; font-family: var(--font-sans, sans-serif); font-size: 10.5px; }}
  td:first-child, th:first-child {{ text-align: left; }}
  .pill {{ display: inline-block; padding: 1px 6px; border-radius: 4px; font-size: 9.5px; font-weight: 700; }}
  .pill-pass {{ background: rgba(52,211,153,0.16); color: #34d399; }}
  .pill-fail {{ background: rgba(248,113,113,0.18); color: #f87171; }}
  svg {{ display: block; width: 100%; }}
  @media (max-width: 560px) {{
    .grid-kpi {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }}
    .grid-2 {{ grid-template-columns: 1fr; }}
  }}
</style>
</head>
<body>
  <div class="grid-kpi" id="kpis"></div>

  <div class="grid-2">
    <div class="card" style="margin-bottom:0">
      <h3>All-6-Age Equilibrium Credit Price &amp; Corridors</h3>
      <p class="sub">Zero-save equilibrium solve directly from live mod scripts (shaded = healthy CI corridor).</p>
      <div id="age-price-chart" style="height:215px;"></div>
    </div>
    <div class="card" style="margin-bottom:0">
      <h3>All-6-Age Jacobian Spectral Radius &rho;(J<sub>x</sub>)</h3>
      <p class="sub">Exact Dual64 dF/dx max eigenvalue per Age (dashed line = 1.000 stability boundary).</p>
      <div id="age-rho-chart" style="height:215px;"></div>
    </div>
  </div>

  <div class="card">
    <h3>All-6-Age Stability, Credit S/D Ratio &amp; Monte Carlo Matrix</h3>
    <p class="sub">Evaluated directly from live MnT-EU5 .txt files with zero .eu5 saves (Ages 1&ndash;6 + Supply/Demand corridors + 200-path crisis Monte Carlo per Age).</p>
    <div style="overflow-x:auto;"><table id="age-table"></table></div>
  </div>

  <div class="card">
    <h3>Integrated Subsystems: Orderbook, Direct Loans, State Banks &amp; Charters</h3>
    <p class="sub">Live script checks verifying Bourse bid/ask crossing, direct-loan undercut margin, 20% State Bank bailout balance, and charter diplomacy.</p>
    <div style="overflow-x:auto;"><table id="sub-table"></table></div>
  </div>

  <div class="grid-2">
    <div class="card" style="margin-bottom:0">
      <h3>Negative-Feedback Thermostat Proofs</h3>
      <p class="sub">Exact Dual64 partial derivatives verifying M&amp;T self-balancing signs.</p>
      <table id="thermo-table"></table>
    </div>
    <div class="card" style="margin-bottom:0">
      <h3>Age-6 Stress Regimes (War, Glut, Crunch, Peace)</h3>
      <p class="sub">Extreme-shock resilience tests runnable on every GitHub PR.</p>
      <table id="stress-table"></table>
    </div>
  </div>

<script>
const D = {data_json};
const C1 = 'var(--chart-1, #3b82f6)';
const C2 = 'var(--chart-2, #10b981)';
const C3 = 'var(--chart-3, #f59e0b)';
const C5 = 'var(--chart-5, #f43f5e)';
const MUTED = 'var(--muted-foreground, #a1a1aa)';
const BORDER = 'var(--border, #27272a)';
const FG = 'var(--foreground, #f4f4f5)';

const maxRho = Math.max(...D.ages.map(a => a.spectral_radius));
const nExt = D.mod_extraction ? D.mod_extraction.extracted.length : 0;
const nThermo = D.thermostat.filter(t => t.passed).length;
const nStress = D.stress_tests.filter(s => s.passed).length;
const nSub = D.subsystem_checks.filter(s => s.passed).length;
document.getElementById('kpis').innerHTML = [
  {{ lbl: 'CI Suite Status', val: D.all_passed ? 'ALL PASS' : 'CHECK', cls: D.all_passed ? 'good' : 'warn', sub: `Zero saves · ${{D.elapsed_ms.toFixed(0)}} ms total` }},
  {{ lbl: 'Live Mod Constants', val: `${{nExt}} parsed`, cls: 'good', sub: D.mod_extraction ? `${{D.mod_extraction.financing_pm_count}} PMs · ${{D.mod_extraction.warnings.length}} warnings` : 'params.toml' }},
  {{ lbl: 'Max Spectral Radius', val: `ρ = ${{maxRho.toFixed(4)}}`, cls: maxRho <= 1.002 ? 'good' : 'bad', sub: 'Ages 1–6 (Dual64 QR)' }},
  {{ lbl: 'Subsystems & Proofs', val: `${{nSub}}/${{D.subsystem_checks.length}} · ${{nThermo+nStress}}/${{D.thermostat.length+D.stress_tests.length}}`, cls: (nSub===D.subsystem_checks.length && nThermo===D.thermostat.length && nStress===D.stress_tests.length)?'good':'warn', sub: 'OB/Loans/SB/Charters & Shocks' }}
].map(k => `<div class="kpi"><div class="kpi-lbl">${{k.lbl}}</div><div class="kpi-val ${{k.cls}}">${{k.val}}</div><div class="kpi-sub">${{k.sub}}</div></div>`).join('');

// Chart 1: Age 1-6 Credit equilibrium vs corridors
(() => {{
  const el = document.getElementById('age-price-chart');
  const W = 325, H = 215, ml = 42, mr = 14, mt = 14, mb = 28;
  const pw = W - ml - mr, ph = H - mt - mb;
  const minY = -25, maxY = 70;
  const x = i => ml + (i / (D.ages.length - 1)) * pw;
  const y = v => mt + ph * (1 - (v - minY) / (maxY - minY));
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  [-20, 0, 20, 40, 60].forEach(v => {{
    const yy = y(v);
    svg += `<line x1="${{ml}}" y1="${{yy}}" x2="${{W-mr}}" y2="${{yy}}" stroke="${{BORDER}}" stroke-dasharray="2,3"/>`;
    svg += `<text x="${{ml-5}}" y="${{yy+3}}" text-anchor="end" fill="${{MUTED}}" font-size="9" font-family="monospace">${{v>=0?'+':''}}${{v}}%</text>`;
  }});
  // Shaded corridor polygon
  const topPts = D.ages.map((a,i) => `${{x(i).toFixed(1)}},${{y(a.credit_corridor[1]).toFixed(1)}}`).join(' ');
  const botPts = D.ages.slice().reverse().map((a,ri) => `${{x(D.ages.length-1-ri).toFixed(1)}},${{y(a.credit_corridor[0]).toFixed(1)}}`).join(' ');
  svg += `<polygon points="${{topPts}} ${{botPts}}" fill="${{C2}}" opacity="0.14"/>`;
  const path = D.ages.map((a,i) => `${{i===0?'M':'L'}}${{x(i).toFixed(1)}},${{y(a.credit_imp_pct).toFixed(1)}}`).join(' ');
  svg += `<path d="${{path}}" fill="none" stroke="${{C2}}" stroke-width="2.4"/>`;
  D.ages.forEach((a, i) => {{
    const cx = x(i), cy = y(a.credit_imp_pct);
    svg += `<circle cx="${{cx}}" cy="${{cy}}" r="4" fill="${{a.credit_ok ? C2 : C5}}"/>`;
    svg += `<text x="${{cx}}" y="${{cy-8}}" text-anchor="middle" fill="${{FG}}" font-size="9" font-family="monospace">${{a.credit_imp_pct>=0?'+':''}}${{a.credit_imp_pct.toFixed(0)}}%</text>`;
    svg += `<text x="${{cx}}" y="${{H-8}}" text-anchor="middle" fill="${{MUTED}}" font-size="9.5" font-family="monospace">Age ${{a.age}}</text>`;
  }});
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// Chart 2: Age 1-6 Spectral Radius
(() => {{
  const el = document.getElementById('age-rho-chart');
  const W = 325, H = 215, ml = 46, mr = 14, mt = 14, mb = 28;
  const pw = W - ml - mr, ph = H - mt - mb;
  const minY = 0.90, maxY = Math.max(1.015, maxRho + 0.008);
  const y = v => mt + ph * (1 - (Math.max(minY, v) - minY) / (maxY - minY));
  const bw = pw / D.ages.length;
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  [0.92, 0.96, 1.00].forEach(v => {{
    const yy = y(v);
    svg += `<line x1="${{ml}}" y1="${{yy}}" x2="${{W-mr}}" y2="${{yy}}" stroke="${{v===1.0?C5:BORDER}}" stroke-dasharray="${{v===1.0?'4,3':'2,3'}}"/>`;
    svg += `<text x="${{ml-5}}" y="${{yy+3}}" text-anchor="end" fill="${{v===1.0?C5:MUTED}}" font-size="9" font-family="monospace">${{v.toFixed(2)}}</text>`;
  }});
  D.ages.forEach((a, i) => {{
    const cx = ml + (i + 0.5) * bw;
    const barW = Math.min(26, bw * 0.55);
    const yy = y(a.spectral_radius);
    const col = a.spectral_radius <= 1.0 ? C2 : (a.spectral_radius <= 1.003 ? C3 : C5);
    svg += `<rect x="${{cx - barW/2}}" y="${{yy}}" width="${{barW}}" height="${{Math.max(2, y(minY) - yy)}}" rx="3" fill="${{col}}" opacity="0.88"/>`;
    svg += `<text x="${{cx}}" y="${{yy-5}}" text-anchor="middle" fill="${{FG}}" font-size="8.5" font-family="monospace">${{a.spectral_radius.toFixed(3)}}</text>`;
    svg += `<text x="${{cx}}" y="${{H-8}}" text-anchor="middle" fill="${{MUTED}}" font-size="9.5" font-family="monospace">Age ${{a.age}}</text>`;
  }});
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// Table 1: Ages 1-6 (including S/D ratios!)
document.getElementById('age-table').innerHTML = `<thead><tr>
  <th>Age</th><th>Credit Eq</th><th>S/D Eff</th><th>S/D Net</th><th>Rate</th><th>Bourse %</th><th>&rho;(J<sub>x</sub>)</th><th>MC</th><th>Gate</th>
</tr></thead><tbody>` + D.ages.map(a => {{
  const ok = a.credit_ok && a.sd_ok && a.bourse_share_ok && a.stable_ok && a.mc_ok;
  return `<tr>
    <td>Age ${{a.age}} (${{a.name.split('(')[1].replace(')','')}})</td>
    <td class="${{a.credit_ok?'good':'bad'}}">${{a.credit_imp_pct>=0?'+':''}}${{a.credit_imp_pct.toFixed(1)}}%</td>
    <td class="${{a.sd_ok?'good':'bad'}}">${{a.sd_eff_ratio.toFixed(2)}}</td>
    <td>${{a.sd_net_ratio.toFixed(2)}}</td>
    <td>${{a.avg_rate_pct.toFixed(1)}}%</td>
    <td class="${{a.bourse_share_ok?'':'bad'}}">${{a.bank_bourse_share_pct.toFixed(1)}}%</td>
    <td class="${{a.stable_ok?'good':'warn'}}">${{a.spectral_radius.toFixed(4)}}</td>
    <td>${{a.mc_survival_pct.toFixed(0)}}%</td>
    <td><span class="pill ${{ok?'pill-pass':'pill-fail'}}">${{ok?'PASS':'FAIL'}}</span></td>
  </tr>`;
}}).join('') + `</tbody>`;

// Table 1b: Integrated Subsystems
document.getElementById('sub-table').innerHTML = `<thead><tr>
  <th>Subsystem</th><th>Invariant Check</th><th>Measured Metric</th><th>Gate</th>
</tr></thead><tbody>` + D.subsystem_checks.map(s => `<tr>
  <td>${{s.subsystem}}</td>
  <td style="text-align:left">${{s.name}}</td>
  <td style="color:${{MUTED}}">${{s.metric}}</td>
  <td><span class="pill ${{s.passed?'pill-pass':'pill-fail'}}">${{s.passed?'PASS':'FAIL'}}</span></td>
</tr>`).join('') + `</tbody>`;

// Table 2: Thermostat
document.getElementById('thermo-table').innerHTML = `<thead><tr><th>Partial Derivative Check</th><th>Value</th><th>Gate</th></tr></thead><tbody>`
  + D.thermostat.map(t => `<tr>
    <td>${{t.name.split('(')[0].trim()}}</td>
    <td>${{t.deriv_value>=0?'+':''}}${{t.deriv_value.toFixed(4)}}</td>
    <td><span class="pill ${{t.passed?'pill-pass':'pill-fail'}}">${{t.passed?'PASS':'FAIL'}}</span></td>
  </tr>`).join('') + `</tbody>`;

// Table 3: Stress
document.getElementById('stress-table').innerHTML = `<thead><tr><th>Stress Regime</th><th>Credit</th><th>Vault&times;</th><th>Gate</th></tr></thead><tbody>`
  + D.stress_tests.map(s => `<tr>
    <td>${{s.name.split('(')[0].trim()}}</td>
    <td>${{s.credit_imp_pct>=0?'+':''}}${{s.credit_imp_pct.toFixed(1)}}%</td>
    <td>${{s.top1_vault_ratio_to_base.toFixed(2)}}&times;</td>
    <td><span class="pill ${{s.passed?'pill-pass':'pill-fail'}}">${{s.passed?'PASS':'FAIL'}}</span></td>
  </tr>`).join('') + `</tbody>`;
</script>
</body>
</html>
"##
    );
    std::fs::write(out_path, html)?;
    Ok(())
}
