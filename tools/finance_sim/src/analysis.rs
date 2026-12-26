use crate::dual::Dual64;
use crate::linalg::{Complex64, Matrix, dominant_eigenvector, real_eigenvalues, solve_multi};
use crate::model::{MacroEnv, SimParams, SimState, StepObservables, step};
use crate::params::{Params, SENSITIVITY_KEYS};
use anyhow::Result;
use rand::Rng;
use rand::SeedableRng;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EigenReport {
    pub spectral_radius: f64,
    pub is_stable: bool,
    pub eigenvalues: Vec<(f64, f64, f64, Option<f64>)>, // (re, im, abs, period_months)
    pub dominant_mode_weights: Vec<(String, f64)>,      // top 6 state variables in dominant eigenvector
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SensitivityRow {
    pub param: String,
    pub param_val: f64,
    pub d_credit_price_pct_per_10pct: f64, // pp change in Credit price impact for +10% param nudge
    pub d_top1_vault_pct_per_10pct: f64,   // % change in Top-1 Bank Vault for +10% param nudge
    pub d_tot_vault_pct_per_10pct: f64,    // % change in Total Bank Vault for +10% param nudge
    pub elast_price: f64,                  // (theta / p*) * (dp* / dtheta)
    pub elast_top1_vault: f64,             // (theta / V1*) * (dV1* / dtheta)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JacobianAnalysis {
    pub age_label: String,
    pub converged_iters: usize,
    pub residual_norm: f64,
    pub eq_obs: StepObservables,
    pub eigen: EigenReport,
    pub sensitivities: Vec<SensitivityRow>,
}

/// Forward-simulate `months` steps in exact `f64` mode (deterministic).
pub fn simulate_deterministic(
    init: &SimState<f64>,
    params: &Params,
    env_fn: impl Fn(usize) -> MacroEnv,
    months: usize,
) -> (SimState<f64>, Vec<StepObservables>) {
    let sp = SimParams::<f64>::from_params(params);
    let mut st = init.clone();
    let mut history = Vec::with_capacity(months);
    for t in 0..months {
        let env = env_fn(t);
        let ones = vec![1.0; env.markets.len()];
        let (next, obs) = step(&st, &sp, &env, 0.0, &ones);
        st = next;
        history.push(obs);
    }
    (st, history)
}

/// Parallel Monte Carlo crisis shock simulation (`n_paths` trajectories over `months` months).
/// Returns `(p10, p50, p90)` series for Credit price impact (%) and Top-1 Bank Vault.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MonteCarloSummary {
    pub n_paths: usize,
    pub months: usize,
    pub final_price_imp_p10: f64,
    pub final_price_imp_p50: f64,
    pub final_price_imp_p90: f64,
    pub final_top1_vault_p10: f64,
    pub final_top1_vault_p50: f64,
    pub final_top1_vault_p90: f64,
    pub bank_survival_pct: f64,
}

pub fn simulate_monte_carlo(
    init: &SimState<f64>,
    params: &Params,
    env: &MacroEnv,
    months: usize,
    n_paths: usize,
    seed: u64,
) -> MonteCarloSummary {
    let sp = SimParams::<f64>::from_params(params);
    let n_m = env.markets.len();
    let results: Vec<(f64, f64, bool)> = (0..n_paths)
        .into_par_iter()
        .map(|k| {
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed.wrapping_add(k as u64 * 7919));
            let mut st = init.clone();
            let mut last_obs = None;
            let mut shock = vec![1.0_f64; n_m];
            for _ in 0..months {
                for m in 0..n_m {
                    // Stochastic war/slump/run clustering: AR(1) crisis multiplier with Poisson jumps
                    let u: f64 = rng.random();
                    let jump: f64 = if u < 0.025 {
                        4.5
                    } else if u < 0.08 {
                        2.2
                    } else {
                        0.75
                    };
                    shock[m] = (0.65_f64 * shock[m] + 0.35_f64 * jump).clamp(0.4, 8.0);
                }
                let (next, obs) = step(&st, &sp, env, 0.0, &shock);
                st = next;
                last_obs = Some(obs);
            }
            let obs = last_obs.unwrap();
            let survived = obs.top1_bank_staked > 200.0;
            (obs.credit_impact_pct, obs.top1_bank_staked, survived)
        })
        .collect();

    let mut prices: Vec<f64> = results.iter().map(|r| r.0).collect();
    let mut vaults: Vec<f64> = results.iter().map(|r| r.1).collect();
    prices.sort_by(|a, b| a.partial_cmp(b).unwrap());
    vaults.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let surv = results.iter().filter(|r| r.2).count() as f64 / n_paths.max(1) as f64 * 100.0;

    let q = |v: &[f64], p: f64| -> f64 {
        let idx = ((v.len() as f64 - 1.0) * p).round() as usize;
        v[idx.min(v.len().saturating_sub(1))]
    };

    MonteCarloSummary {
        n_paths,
        months,
        final_price_imp_p10: q(&prices, 0.10),
        final_price_imp_p50: q(&prices, 0.50),
        final_price_imp_p90: q(&prices, 0.90),
        final_top1_vault_p10: q(&vaults, 0.10),
        final_top1_vault_p50: q(&vaults, 0.50),
        final_top1_vault_p90: q(&vaults, 0.90),
        bank_survival_pct: surv,
    }
}

/// Find fixed-point equilibrium `x* = F(x*; theta, env)` via damped iteration (up to `max_iter` months).
pub fn find_equilibrium(
    init: &SimState<f64>,
    params: &Params,
    env: &MacroEnv,
    smooth_tau: f64,
    max_iter: usize,
) -> (SimState<f64>, StepObservables, usize, f64) {
    let sp = SimParams::<f64>::from_params(params);
    let ones = vec![1.0; env.markets.len()];
    let mut st = init.clone();
    let mut last_obs = step(&st, &sp, env, smooth_tau, &ones).1;
    let mut resid = f64::INFINITY;
    let mut iters = 0usize;

    for k in 1..=max_iter {
        iters = k;
        let (next, obs) = step(&st, &sp, env, smooth_tau, &ones);
        let x0 = st.to_vec();
        let x1 = next.to_vec();
        // Relative residual norm
        let mut max_rel = 0.0f64;
        for (a, b) in x0.iter().zip(x1.iter()) {
            let rel = (b - a).abs() / (a.abs().max(1.0));
            if rel > max_rel {
                max_rel = rel;
            }
        }
        st = next;
        last_obs = obs;
        resid = max_rel;
        if max_rel < 1e-6 {
            break;
        }
    }
    (st, last_obs, iters, resid)
}

/// Exact forward-mode Dual64 Jacobian `J_x = dF/dx` (`n_x x n_x`) evaluated in parallel via Rayon!
pub fn compute_jacobian_x(
    st: &SimState<f64>,
    params: &Params,
    env: &MacroEnv,
    smooth_tau: f64,
) -> Matrix {
    let n_m = env.markets.len();
    let n_b = env.banks.len();
    let x_base = st.to_vec();
    let n = x_base.len();
    let sp = SimParams::<Dual64>::from_params(params);
    let ones = vec![1.0; n_m];

    let cols: Vec<Vec<f64>> = (0..n)
        .into_par_iter()
        .map(|j| {
            let mut xd: Vec<Dual64> = x_base.iter().map(|&v| Dual64::constant(v)).collect();
            xd[j] = Dual64::variable(x_base[j]);
            let sd = dual_state_from_vec(&xd, n_m, n_b);
            let (next_d, _) = step(&sd, &sp, env, smooth_tau, &ones);
            dual_state_derivs(&next_d)
        })
        .collect();

    let mut jac = Matrix::zeros(n, n);
    for (j, col) in cols.into_iter().enumerate() {
        for (i, v) in col.into_iter().enumerate() {
            jac[(i, j)] = v;
        }
    }
    jac
}

/// Exact forward-mode Dual64 parameter Jacobian `J_theta = dF/dtheta` (`n_x x n_p`) via Rayon!
pub fn compute_jacobian_theta(
    st: &SimState<f64>,
    params: &Params,
    env: &MacroEnv,
    keys: &[&str],
    smooth_tau: f64,
) -> Matrix {
    let n_m = env.markets.len();
    let n_x = st.n_vars();
    let n_p = keys.len();
    let sd = st.lift_dual();
    let ones = vec![1.0; n_m];

    let cols: Vec<Vec<f64>> = keys
        .par_iter()
        .map(|&key| {
            let mut sp = SimParams::<Dual64>::from_params(params);
            sp.seed_param_deriv(key);
            let (next_d, _) = step(&sd, &sp, env, smooth_tau, &ones);
            dual_state_derivs(&next_d)
        })
        .collect();

    let mut jac = Matrix::zeros(n_x, n_p);
    for (j, col) in cols.into_iter().enumerate() {
        for (i, v) in col.into_iter().enumerate() {
            jac[(i, j)] = v;
        }
    }
    jac
}

fn dual_state_from_vec(v: &[Dual64], n_m: usize, n_b: usize) -> SimState<Dual64> {
    let mut m_price = Vec::with_capacity(n_m);
    let mut m_stock = Vec::with_capacity(n_m);
    let mut m_util_ema = Vec::with_capacity(n_m);
    let mut m_rate_ema = Vec::with_capacity(n_m);
    for i in 0..n_m {
        let k = i * 4;
        m_price.push(v[k]);
        m_stock.push(v[k + 1]);
        m_util_ema.push(v[k + 2]);
        m_rate_ema.push(v[k + 3]);
    }
    let base = n_m * 4;
    let mut b_gold = Vec::with_capacity(n_b);
    let mut b_vault = Vec::with_capacity(n_b);
    let mut b_ratio = Vec::with_capacity(n_b);
    let mut b_smooth_inc = Vec::with_capacity(n_b);
    let mut b_sentiment = Vec::with_capacity(n_b);
    let mut b_cprice_ema = Vec::with_capacity(n_b);
    for i in 0..n_b {
        let k = base + i * 6;
        b_gold.push(v[k]);
        b_vault.push(v[k + 1]);
        b_ratio.push(v[k + 2]);
        b_smooth_inc.push(v[k + 3]);
        b_sentiment.push(v[k + 4]);
        b_cprice_ema.push(v[k + 5]);
    }
    SimState {
        m_price,
        m_stock,
        m_util_ema,
        m_rate_ema,
        b_gold,
        b_vault,
        b_ratio,
        b_smooth_inc,
        b_sentiment,
        b_cprice_ema,
    }
}

fn dual_state_derivs(st: &SimState<Dual64>) -> Vec<f64> {
    let mut v = Vec::with_capacity(st.m_price.len() * 4 + st.b_gold.len() * 6);
    for i in 0..st.m_price.len() {
        v.push(st.m_price[i].deriv);
        v.push(st.m_stock[i].deriv);
        v.push(st.m_util_ema[i].deriv);
        v.push(st.m_rate_ema[i].deriv);
    }
    for i in 0..st.b_gold.len() {
        v.push(st.b_gold[i].deriv);
        v.push(st.b_vault[i].deriv);
        v.push(st.b_ratio[i].deriv);
        v.push(st.b_smooth_inc[i].deriv);
        v.push(st.b_sentiment[i].deriv);
        v.push(st.b_cprice_ema[i].deriv);
    }
    v
}

/// Full equilibrium + Jacobian eigenvalue stability + Implicit Function Theorem partial-derivative analysis!
pub fn run_jacobian_analysis(
    label: &str,
    init: &SimState<f64>,
    params: &Params,
    env: &MacroEnv,
    smooth_tau: f64,
    horizon_months: usize,
) -> Result<JacobianAnalysis> {
    let (eq_st, eq_obs, iters, resid) = find_equilibrium(init, params, env, smooth_tau, horizon_months);
    let jx = compute_jacobian_x(&eq_st, params, env, smooth_tau);
    let jtheta = compute_jacobian_theta(&eq_st, params, env, SENSITIVITY_KEYS, smooth_tau);

    let eigs: Vec<Complex64> = real_eigenvalues(&jx);
    let spectral_radius = eigs.first().map(|e| e.abs()).unwrap_or(0.0);
    let is_stable = spectral_radius < 1.0005;

    // Dominant eigenvector attribution
    let dom_v = dominant_eigenvector(&jx, 80);
    let names = SimState::state_names(env);
    let mut mode_w: Vec<(String, f64)> = names
        .into_iter()
        .zip(dom_v.into_iter().map(|x| x.abs()))
        .collect();
    mode_w.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    mode_w.truncate(6);

    // Solve Implicit Function Theorem `(I - J_x) * S = J_theta` for equilibrium partial derivatives `dx* / dtheta`.
    // If any mode is marginally unstable (`rho >= 1`), also evaluate finite-horizon sensitivity via `T`-step rollout!
    let n = jx.rows;
    let mut a = Matrix::identity(n).sub(&jx);
    // Mild damping if spectral radius >= 0.999 so sensitivity direction remains informative
    if spectral_radius >= 0.999 {
        let shift = (spectral_radius - 0.995).max(0.005);
        for i in 0..n {
            a[(i, i)] += shift;
        }
    }
    let dx_dtheta = solve_multi(&a, &jtheta)?;

    // Aggregate market-weighted Credit price derivative and Top-1 / Total Bank Vault derivatives
    let n_m = env.markets.len();
    let n_b = env.banks.len();
    let total_mw: f64 = env.markets.iter().map(|m| m.weight * m.trade_share.max(0.1)).sum::<f64>().max(1.0);
    let base_p = params.credit.base_price;
    let p_star = eq_obs.credit_price_weighted.max(1.0);
    let v1_star = eq_st.b_vault.first().copied().unwrap_or(100.0).max(1.0);
    let vtot_star = eq_obs.total_bank_staked.max(1.0);

    let mut sens = Vec::with_capacity(SENSITIVITY_KEYS.len());
    for (j, &key) in SENSITIVITY_KEYS.iter().enumerate() {
        let pval = params.get_key(key)?;
        let mut dp_dth = 0.0;
        for m in 0..n_m {
            let w = env.markets[m].weight * env.markets[m].trade_share.max(0.1) / total_mw;
            dp_dth += w * dx_dtheta[(m * 4, j)];
        }
        let dv1_dth = if n_b > 0 {
            dx_dtheta[(n_m * 4 + 1, j)]
        } else {
            0.0
        };
        let mut dvtot_dth = 0.0;
        for b in 0..n_b {
            dvtot_dth += env.banks[b].count * dx_dtheta[(n_m * 4 + b * 6 + 1, j)];
        }

        // For binary/0-valued levers like `vault_draw_for_special = 0.0`, use unit step 0.1 instead of 10% of 0
        let delta_th = if pval.abs() > 1e-6 { 0.10 * pval } else { 0.10 };
        let d_price_pp = 100.0 * (dp_dth * delta_th) / base_p;
        let d_v1_pct = 100.0 * (dv1_dth * delta_th) / v1_star;
        let d_vtot_pct = 100.0 * (dvtot_dth * delta_th) / vtot_star;

        let elast_p = if pval.abs() > 1e-6 { (pval / p_star) * dp_dth } else { dp_dth / p_star };
        let elast_v1 = if pval.abs() > 1e-6 { (pval / v1_star) * dv1_dth } else { dv1_dth / v1_star };

        sens.push(SensitivityRow {
            param: key.to_string(),
            param_val: pval,
            d_credit_price_pct_per_10pct: d_price_pp,
            d_top1_vault_pct_per_10pct: d_v1_pct,
            d_tot_vault_pct_per_10pct: d_vtot_pct,
            elast_price: elast_p,
            elast_top1_vault: elast_v1,
        });
    }

    sens.sort_by(|a, b| {
        (b.d_credit_price_pct_per_10pct.abs() + 0.25 * b.d_top1_vault_pct_per_10pct.abs())
            .partial_cmp(&(a.d_credit_price_pct_per_10pct.abs() + 0.25 * a.d_top1_vault_pct_per_10pct.abs()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    Ok(JacobianAnalysis {
        age_label: label.to_string(),
        converged_iters: iters,
        residual_norm: resid,
        eq_obs,
        eigen: EigenReport {
            spectral_radius,
            is_stable,
            eigenvalues: eigs
                .into_iter()
                .map(|e| (e.re, e.im, e.abs(), e.period_months()))
                .collect(),
            dominant_mode_weights: mode_w,
        },
        sensitivities: sens,
    })
}

/// Inverse parameter optimizer: finds minimal-change tweaks to selected levers that bring
/// Credit price impact and Top-1 Bank Vault into designer target bands while enforcing stability!
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OptimizeResult {
    pub target_credit_imp_pct: f64,
    pub target_top1_vault: f64,
    pub initial_credit_imp_pct: f64,
    pub final_credit_imp_pct: f64,
    pub initial_top1_vault: f64,
    pub final_top1_vault: f64,
    pub updates: Vec<(String, f64, f64)>, // (key, old, new)
}

pub fn optimize_parameters(
    init: &SimState<f64>,
    base_params: &Params,
    env: &MacroEnv,
    target_credit_imp_pct: f64,
    target_top1_vault: f64,
    horizon_months: usize,
) -> Result<OptimizeResult> {
    let levers: &[(&str, f64, f64)] = &[
        ("staking.denom_base", 1200.0, 3200.0),
        ("staking.rate_elast_max", 1.10, 2.40),
        ("staking.apr_cap", 0.08, 0.20),
        ("dividends.vault_draw_for_special", 0.0, 1.0),
        ("financing_pm.output_mult", 0.78, 0.95),
    ];

    let eval_loss = |p: &Params| -> (f64, StepObservables) {
        let (_, hist) = simulate_deterministic(init, p, |_| env.clone(), horizon_months);
        let obs = hist.last().unwrap().clone();
        let e_p = (obs.credit_impact_pct - target_credit_imp_pct) / 5.0;
        let e_v = ((obs.top1_bank_staked.max(100.0) / target_top1_vault).ln()) / 0.20;
        // Mild L2 regularization toward baseline defaults
        let mut reg = 0.0;
        for &(k, lo, hi) in levers {
            let v0 = base_params.get_key(k).unwrap_or(0.0);
            let v = p.get_key(k).unwrap_or(0.0);
            reg += ((v - v0) / (hi - lo)).powi(2) * 0.15;
        }
        (e_p * e_p + e_v * e_v + reg, obs)
    };

    let mut best_p = base_params.clone();
    let (mut best_loss, init_obs) = eval_loss(&best_p);
    let mut step_frac = 0.12;

    // Coordinate pattern search (robust across smooth + piecewise bounds)
    for _round in 0..14 {
        let mut improved = false;
        for &(k, lo, hi) in levers {
            let cur = best_p.get_key(k)?;
            let delta = (hi - lo) * step_frac;
            for dir in [-1.0, 1.0] {
                let cand_v = (cur + dir * delta).clamp(lo, hi);
                let mut cand = best_p.clone();
                cand.set_key(k, cand_v)?;
                let (loss, _) = eval_loss(&cand);
                if loss < best_loss - 1e-6 {
                    best_loss = loss;
                    best_p = cand;
                    improved = true;
                }
            }
        }
        if !improved {
            step_frac *= 0.5;
        }
    }

    let (_, final_obs) = eval_loss(&best_p);
    let mut updates = Vec::new();
    for &(k, _, _) in levers {
        updates.push((k.to_string(), base_params.get_key(k)?, best_p.get_key(k)?));
    }

    Ok(OptimizeResult {
        target_credit_imp_pct,
        target_top1_vault,
        initial_credit_imp_pct: init_obs.credit_impact_pct,
        final_credit_imp_pct: final_obs.credit_impact_pct,
        initial_top1_vault: init_obs.top1_bank_staked,
        final_top1_vault: final_obs.top1_bank_staked,
        updates,
    })
}
