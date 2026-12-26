mod analysis;
mod bank_lifecycle_sim;
mod benchmarks;
mod charter_sim;
mod ci_suite;
mod dashboard;
mod dual;
mod linalg;
mod mod_reader;
mod model;
mod orderbook_sim;
mod params;
mod save_parser;
mod system_id;
mod validate;

use analysis::{optimize_parameters, run_jacobian_analysis, simulate_deterministic, simulate_monte_carlo};
use anyhow::{Result, bail};
use benchmarks::{CANONICAL_AGES, build_benchmark_age};
use ci_suite::{format_markdown_summary, run_zero_save_ci_suite, write_ci_dashboard};
use dashboard::write_validation_dashboard;
use model::{age_for_year, build_archetype_env, build_fullmap_env};
use params::Params;
use save_parser::parse_save;
use std::path::PathBuf;
use validate::run_full_validation;

fn print_usage() {
    eprintln!(
        r#"mnt-finance-sim — Rust Differentiable Banking/Credit/Bourse Simulator & Zero-Save CI Gate

USAGE:
  mnt-finance-sim ci-check [--mod-root <MnT-EU5>] [--params params.toml] [--max-rho 1.005] [--html ci.html] [--markdown] [--set k=v ...]
  mnt-finance-sim all-ages [--mod-root <MnT-EU5>] [--params params.toml] [--set k=v ...]
  mnt-finance-sim ab       [--mod-root <MnT-EU5>] [--age 1..6 | --save <file.eu5>] --months <N> [--mc <paths>] --set k=v ...
  mnt-finance-sim jacobian [--mod-root <MnT-EU5>] [--age 1..6 | --save <file.eu5>] [--fullmap] [--set k=v ...]
  mnt-finance-sim optimize [--mod-root <MnT-EU5>] [--age 1..6 | --save <file.eu5>] --target-credit <pct> --target-vault <gold>
  mnt-finance-sim validate [--params params.toml] [--html report.html] [--json report.json]
"#
    );
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return Ok(());
    }
    let cmd = args[0].as_str();
    let mut params_path = PathBuf::from("params.toml");
    let mut mod_root: Option<PathBuf> = None;
    let mut save_path: Option<PathBuf> = None;
    let mut html_out: Option<PathBuf> = None;
    let mut json_out: Option<PathBuf> = None;
    let mut year: u32 = 1750;
    let mut age_arg: u8 = 6;
    let mut months: usize = 360;
    let mut mc_paths: usize = 0;
    let mut fullmap = false;
    let mut markdown = false;
    let mut target_credit = 10.0f64;
    let mut target_vault = 120_000.0f64;
    let mut max_rho = 1.005f64;
    let mut overrides: Vec<(String, f64)> = Vec::new();
    let mut preset: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--params" => {
                i += 1;
                params_path = PathBuf::from(&args[i]);
            }
            "--mod-root" => {
                i += 1;
                mod_root = Some(PathBuf::from(&args[i]));
            }
            "--save" => {
                i += 1;
                save_path = Some(PathBuf::from(&args[i]));
            }
            "--html" => {
                i += 1;
                html_out = Some(PathBuf::from(&args[i]));
            }
            "--json" => {
                i += 1;
                json_out = Some(PathBuf::from(&args[i]));
            }
            "--year" => {
                i += 1;
                year = args[i].parse()?;
            }
            "--age" => {
                i += 1;
                age_arg = args[i].parse()?;
            }
            "--months" => {
                i += 1;
                months = args[i].parse()?;
            }
            "--mc" => {
                i += 1;
                mc_paths = args[i].parse()?;
            }
            "--fullmap" => fullmap = true,
            "--markdown" => markdown = true,
            "--preset" => {
                i += 1;
                preset = Some(args[i].clone());
            }
            "--target-credit" => {
                i += 1;
                target_credit = args[i].parse()?;
            }
            "--target-vault" => {
                i += 1;
                target_vault = args[i].parse()?;
            }
            "--max-rho" => {
                i += 1;
                max_rho = args[i].parse()?;
            }
            "--set" => {
                i += 1;
                let kv = &args[i];
                let (k, v) = kv
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("--set expects key=value, got {}", kv))?;
                overrides.push((k.to_string(), v.parse()?));
            }
            other => bail!("unknown argument: {}", other),
        }
        i += 1;
    }

    let mut base_params = Params::load(&params_path)?;
    if let Some(ref pr) = preset {
        base_params.apply_commit_preset(pr)?;
    }

    match cmd {
        "validate" => {
            let rep = run_full_validation(&base_params)?;
            println!("\n=== SYSTEM IDENTIFICATION (C++ Engine Curves) ===");
            println!(
                "  Market rows: {} | price_target_k = {:.3}, stock_w = {:.3} | R^2 = {:.4} (MAE = {:.2} pp)",
                rep.system_id.n_market_rows,
                rep.system_id.price_target_k,
                rep.system_id.price_target_stock_w,
                rep.system_id.price_r2,
                rep.system_id.price_mae_pct
            );
            println!(
                "  Financed PM: slope = {:.3}, shift = {:.3}, baseline PM share = {:.1}%",
                rep.system_id.pm_adopt_slope,
                rep.system_id.pm_adopt_shift,
                rep.system_id.pm_share_of_demand * 100.0
            );
            println!("\n=== CALIBRATION + BLIND HOLDOUT A/B VALIDATION ===");
            println!(
                "  {:<28} {:<8} {:<10} {:>9} {:>9} {:>8} {:>10} {:>10}",
                "Run", "Split", "Mode", "Actual", "Pred", "Err(pp)", "ActStk", "PredStk"
            );
            for r in &rep.rows {
                println!(
                    "  {:<28} {:<8} {:<10} {:>+8.1}% {:>+8.1}% {:>+7.1} {:>9.1}k {:>9.1}k",
                    r.run_name,
                    if r.is_holdout { "HOLDOUT" } else { "CAL" },
                    r.mode,
                    r.actual_credit_imp_pct,
                    r.pred_credit_imp_pct,
                    r.err_credit_pp,
                    r.actual_staked_gold / 1000.0,
                    r.pred_staked_gold / 1000.0,
                );
            }
            println!(
                "\n  Holdout Credit MAE = {:.2} pp | Full MAE = {:.2} pp | 1600 Rank Order = {}",
                rep.holdout_credit_mae_pp,
                rep.full_trajectory_credit_mae_pp,
                if rep.rank_order_correct { "PASS" } else { "FAIL" }
            );
            println!("\n=== AGE-6 JACOBIAN STABILITY & TOP SENSITIVITIES ===");
            println!(
                "  Spectral Radius rho(J_x) = {:.5} ({}) | Eq Credit = {:+.1}% | Eq Top1 Vault = {:.1}k",
                rep.jacobian_age6.eigen.spectral_radius,
                if rep.jacobian_age6.eigen.is_stable { "STABLE" } else { "UNSTABLE" },
                rep.jacobian_age6.eq_obs.credit_impact_pct,
                rep.jacobian_age6.eq_obs.top1_bank_staked / 1000.0
            );
            println!("  Dominant mode states: {:?}", rep.jacobian_age6.eigen.dominant_mode_weights);
            println!("  Top 8 partial-derivative levers (+10% nudge -> Credit pp / Top1 Vault %):");
            for s in rep.jacobian_age6.sensitivities.iter().take(8) {
                println!(
                    "    {:<34} = {:>8.3}  =>  Credit {:>+6.2} pp | Top1 Vault {:>+6.1}%",
                    s.param, s.param_val, s.d_credit_price_pct_per_10pct, s.d_top1_vault_pct_per_10pct
                );
            }
            println!("\n=== A PRIORI A/B TEST: 1750->1800 SPECIAL DIVIDEND FIX ===");
            let ex = &rep.ab_special_div_fix_1750_1800;
            println!(
                "  Baseline  (4e1b68fc): Credit {:+.1}% | Top1 Vault {:>6.1}k | Total Vault {:>6.1}k | rho = {:.4}",
                ex.baseline_credit_imp_pct, ex.baseline_top1_vault / 1000.0, ex.baseline_total_vault / 1000.0, ex.baseline_rho
            );
            println!(
                "  Candidate (draw=.25): Credit {:+.1}% | Top1 Vault {:>6.1}k | Total Vault {:>6.1}k | rho = {:.4}",
                ex.candidate_credit_imp_pct, ex.candidate_top1_vault / 1000.0, ex.candidate_total_vault / 1000.0, ex.candidate_rho
            );
            println!(
                "\n=== MONTE CARLO CRISIS SHOCKS ({} paths x {}m) ===",
                rep.mc_age6.n_paths, rep.mc_age6.months
            );
            println!(
                "  Credit Impact p10/p50/p90: {:+.1}% / {:+.1}% / {:+.1}% | Top1 Vault p10/p50/p90: {:.0}k / {:.0}k / {:.0}k | Survival: {:.1}%",
                rep.mc_age6.final_price_imp_p10,
                rep.mc_age6.final_price_imp_p50,
                rep.mc_age6.final_price_imp_p90,
                rep.mc_age6.final_top1_vault_p10 / 1000.0,
                rep.mc_age6.final_top1_vault_p50 / 1000.0,
                rep.mc_age6.final_top1_vault_p90 / 1000.0,
                rep.mc_age6.bank_survival_pct,
            );

            if let Some(ref hp) = html_out {
                write_validation_dashboard(&rep, hp)?;
                println!("\nWrote HTML dashboard to {}", hp.display());
            }
            if let Some(ref jp) = json_out {
                std::fs::write(jp, serde_json::to_string_pretty(&rep)?)?;
                println!("Wrote JSON report to {}", jp.display());
            }
        }
        "jacobian" => {
            let mut p = if let Some(ref mr) = mod_root {
                mod_reader::load_params_from_mod(mr, &base_params)?.0
            } else {
                base_params.clone()
            };
            for (k, v) in &overrides {
                p.set_key(k, *v)?;
            }
            let (env, st, lbl) = if let Some(sp) = save_path {
                let snap = parse_save(&sp, "target", year)?;
                let (age, pe) = age_for_year(year);
                let (e, s) = if fullmap {
                    build_fullmap_env(&snap, &p, age, pe)
                } else {
                    build_archetype_env(&snap, &p, age, pe)
                };
                (e, s, format!("Save Year {}", year))
            } else {
                let spec = &CANONICAL_AGES[(age_arg.clamp(1, 6) - 1) as usize];
                let (e, s) = build_benchmark_age(spec, &p);
                (e, s, spec.name.to_string())
            };
            let t0 = std::time::Instant::now();
            let jac = run_jacobian_analysis(&lbl, &st, &p, &env, 0.015, 360)?;
            println!(
                "Computed exact Dual64 Jacobian ({}, {} states) in {:.1}ms | rho = {:.5} ({})",
                lbl,
                st.n_vars(),
                t0.elapsed().as_secs_f64() * 1000.0,
                jac.eigen.spectral_radius,
                if jac.eigen.is_stable { "STABLE" } else { "UNSTABLE" }
            );
            for s in jac.sensitivities.iter().take(12) {
                println!(
                    "  {:<34} = {:>8.3}  =>  Credit {:>+6.2} pp | Top1 Vault {:>+6.1}% | Elast_p = {:>+.3}",
                    s.param, s.param_val, s.d_credit_price_pct_per_10pct, s.d_top1_vault_pct_per_10pct, s.elast_price
                );
            }
        }
        "ab" => {
            let p_base = if let Some(ref mr) = mod_root {
                mod_reader::load_params_from_mod(mr, &base_params)?.0
            } else {
                base_params.clone()
            };
            let mut cand_p = p_base.clone();
            for (k, v) in &overrides {
                cand_p.set_key(k, *v)?;
            }
            let (env, st, lbl) = if let Some(sp) = save_path {
                let snap = parse_save(&sp, "target", year)?;
                let (age, pe) = age_for_year(year);
                let (e, s) = if fullmap {
                    build_fullmap_env(&snap, &p_base, age, pe)
                } else {
                    build_archetype_env(&snap, &p_base, age, pe)
                };
                (e, s, format!("Save Year {}", year))
            } else {
                let spec = &CANONICAL_AGES[(age_arg.clamp(1, 6) - 1) as usize];
                let (e, s) = build_benchmark_age(spec, &p_base);
                (e, s, spec.name.to_string())
            };
            let (_, hb) = simulate_deterministic(&st, &p_base, |_| env.clone(), months);
            let (_, hc) = simulate_deterministic(&st, &cand_p, |_| env.clone(), months);
            let ob = hb.last().unwrap();
            let oc = hc.last().unwrap();
            println!("=== A/B COMPARISON ({}, {} months) ===", lbl, months);
            println!("  Credit Price Impact: {:>+6.2}%  ->  {:>+6.2}%  (delta {:>+6.2} pp)", ob.credit_impact_pct, oc.credit_impact_pct, oc.credit_impact_pct - ob.credit_impact_pct);
            println!("  Total Bank Staked:   {:>8.1}k -> {:>8.1}k", ob.total_bank_staked / 1000.0, oc.total_bank_staked / 1000.0);
            println!("  Top-1 Bank Staked:   {:>8.1}k -> {:>8.1}k", ob.top1_bank_staked / 1000.0, oc.top1_bank_staked / 1000.0);
            println!("  Total Bank MCap:     {:>8.1}k -> {:>8.1}k", ob.total_bank_mcap / 1000.0, oc.total_bank_mcap / 1000.0);
            println!("  Bank Bourse Share:   {:>6.1}%   -> {:>6.1}%", ob.bank_bourse_share_pct, oc.bank_bourse_share_pct);
            println!("  Dividends / mo:      {:>8.1}g -> {:>8.1}g", ob.total_dividends_mo, oc.total_dividends_mo);
            if mc_paths > 0 {
                let mc = simulate_monte_carlo(&st, &cand_p, &env, months, mc_paths, 1234);
                println!("  Monte Carlo ({} paths): Credit p10/p50/p90 = {:+.1}%/{:+.1}%/{:+.1}% | Survival = {:.1}%",
                    mc.n_paths, mc.final_price_imp_p10, mc.final_price_imp_p50, mc.final_price_imp_p90, mc.bank_survival_pct);
            }
        }
        "optimize" => {
            let p_base = if let Some(ref mr) = mod_root {
                mod_reader::load_params_from_mod(mr, &base_params)?.0
            } else {
                base_params.clone()
            };
            let (env, st) = if let Some(sp) = save_path {
                let snap = parse_save(&sp, "target", year)?;
                let (age, pe) = age_for_year(year);
                build_archetype_env(&snap, &p_base, age, pe)
            } else {
                let spec = &CANONICAL_AGES[(age_arg.clamp(1, 6) - 1) as usize];
                build_benchmark_age(spec, &p_base)
            };
            let res = optimize_parameters(&st, &p_base, &env, target_credit, target_vault, months)?;
            println!(
                "=== INVERSE OPTIMIZATION (target Credit {:+.1}%, Top1 Vault {:.0}k) ===",
                res.target_credit_imp_pct,
                res.target_top1_vault / 1000.0
            );
            println!(
                "  Credit Impact: {:+.2}% -> {:+.2}% | Top1 Vault: {:.1}k -> {:.1}k",
                res.initial_credit_imp_pct,
                res.final_credit_imp_pct,
                res.initial_top1_vault / 1000.0,
                res.final_top1_vault / 1000.0
            );
            for (k, old, new) in &res.updates {
                println!("    {:<34}: {:>8.3} -> {:>8.3}", k, old, new);
            }
        }
        "ci-check" | "all-ages" => {
            // Pure ZERO-SAVE CI/CD evaluator reading live constants straight from `--mod-root` across ALL 6 Ages!
            let rep = run_zero_save_ci_suite(mod_root.as_deref(), &base_params, max_rho, &overrides)?;
            if markdown {
                println!("{}", format_markdown_summary(&rep));
            } else {
                if let Some(ref ext) = rep.mod_extraction {
                    println!(
                        "\n=== LIVE MOD EXTRACTION ({} constants, {} Financed PMs, avg out {:.4} -> {:.2}x) ===",
                        ext.extracted.len(),
                        ext.financing_pm_count,
                        ext.financing_pm_avg_output,
                        ext.financing_pm_avg_output / 0.25
                    );
                    if !ext.warnings.is_empty() {
                        for w in &ext.warnings {
                            println!("  [WARN] {}", w);
                        }
                    }
                }
                println!("\n=== ALL-6-AGE ZERO-SAVE EQUILIBRIUM, S/D RATIO & JACOBIAN STABILITY ({:.1} ms) ===", rep.elapsed_ms);
                println!(
                    "  {:<26} {:>8} {:>7} {:>7} {:>6} {:>7} {:>8} {:>6} {:>6}",
                    "Age", "CreditEq", "S/D_Eff", "S/D_Net", "Rate", "Bourse%", "rho(Jx)", "MC%", "Gate"
                );
                for a in &rep.ages {
                    let ok = a.credit_ok && a.sd_ok && a.bourse_share_ok && a.stable_ok && a.mc_ok;
                    println!(
                        "  {:<26} {:>+7.1}% {:>7.2} {:>7.2} {:>5.1}% {:>6.1}% {:>8.4} {:>5.0}% {:>6}",
                        a.name,
                        a.credit_imp_pct,
                        a.sd_eff_ratio,
                        a.sd_net_ratio,
                        a.avg_rate_pct,
                        a.bank_bourse_share_pct,
                        a.spectral_radius,
                        a.mc_survival_pct,
                        if ok { "PASS" } else { "FAIL" }
                    );
                }
                println!("\n=== INTEGRATED SUBSYSTEMS (ORDERBOOK / DIRECT LOANS / STATE BANKS / CHARTERS) ===");
                for s in &rep.subsystem_checks {
                    println!(
                        "  [{}] {:<12} | {:<34} | {}",
                        if s.passed { "PASS" } else { "FAIL" },
                        s.subsystem,
                        s.name,
                        s.metric
                    );
                }
                println!("\n=== THERMOSTAT NEGATIVE-FEEDBACK PROOFS (EXACT DUAL64) ===");
                for t in &rep.thermostat {
                    println!(
                        "  [{}] {:<48} deriv = {:>+9.5}  (need {})",
                        if t.passed { "PASS" } else { "FAIL" },
                        t.name,
                        t.deriv_value,
                        t.expected_sign
                    );
                }
                println!("\n=== AGE-6 STRESS TESTS (WAR / GLUT / CRUNCH / PEACE) ===");
                for s in &rep.stress_tests {
                    println!(
                        "  [{}] {:<36} Credit {:>+6.1}% | Rate {:>5.1}% | Vaultx {:>5.2}x",
                        if s.passed { "PASS" } else { "FAIL" },
                        s.name,
                        s.credit_imp_pct,
                        s.avg_rate_pct,
                        s.top1_vault_ratio_to_base
                    );
                }
            }
            if let Some(ref hp) = html_out {
                write_ci_dashboard(&rep, hp)?;
                eprintln!("Wrote CI dashboard to {}", hp.display());
            }
            if let Some(ref jp) = json_out {
                std::fs::write(jp, serde_json::to_string_pretty(&rep)?)?;
            }
            if cmd == "ci-check" && !rep.all_passed {
                bail!("CI balance & stability gate FAILED");
            }
        }
        _ => {
            print_usage();
            bail!("unknown subcommand: {}", cmd);
        }
    }

    Ok(())
}
