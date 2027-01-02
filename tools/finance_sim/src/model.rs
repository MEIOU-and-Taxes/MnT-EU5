use crate::dual::{Dual64, Scalar};
use crate::params::Params;
use crate::save_parser::SaveSnapshot;
use serde::{Deserialize, Serialize};

/// Exogenous macro environment for a single market at time `t`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketDriver {
    pub name: String,
    pub weight: f64,               // multiplicity (1.0 for real save market, >1 for archetype)
    pub native_supply: f64,        // non-staking building + trade Credit supply
    pub potential_pm_demand: f64,  // maximum Financed PM Credit demand at 100% adoption
    pub base_other_demand: f64,    // Pops + Trade + Sovereign Loan + Burgher Trade Credit demand
    pub avg_pe: f64,               // average production_efficiency (1.0 = 100%, 1.65 = 165% in Age 6)
    pub ongoing_crisis_rate: f64,  // expected monthly ongoing crisis rate (war/siege/devast/plague)
    pub slump_hazard_rate: f64,    // expected monthly slump write-down rate
    pub bank_run_rate: f64,        // expected monthly bank-run shock fraction
    pub trade_share: f64,          // relative trade weight (for branch allocation)
}

/// Exogenous macro environment for a bank cohort at time `t`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BankDriver {
    pub name: String,
    pub count: f64,                // number of banks represented by this cohort (1.0 for real bank)
    pub age_tier: u8,              // 1..=6 institutional fractional-reserve advance tier
    pub leverage_bonus: f64,       // advance bonus (e.g. Swiss/Hansa +0.2..+0.7)
    pub branch_weights: Vec<f64>,  // tier-weighted branch presence per market `m`
    pub loans_receivable: f64,     // direct sovereign loans lent
    pub building_nav: f64,         // foreign building book value
    pub non_staking_margin: f64,   // monthly direct-loan + branch net profit (excluding staking)
    pub target_payout_ratio: f64,  // base dividend payout (typically 0.50)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroEnv {
    pub year: f64,
    pub world_vref: f64,
    pub corp_mcap_total: f64,
    pub markets: Vec<MarketDriver>,
    pub banks: Vec<BankDriver>,
}

/// State vector for M markets and B bank cohorts, parameterized over `S: Scalar`.
/// Market states (4 per market):  [price, stockpile, util_ema, rate_ema]
/// Bank states   (6 per bank):    [gold, staked_vault, stake_ratio, smoothed_inc, sentiment, credit_price_ema]
#[derive(Clone, Debug)]
pub struct SimState<S: Scalar> {
    pub m_price: Vec<S>,
    pub m_stock: Vec<S>,
    pub m_util_ema: Vec<S>,
    pub m_rate_ema: Vec<S>,

    pub b_gold: Vec<S>,
    pub b_vault: Vec<S>,
    pub b_ratio: Vec<S>,
    pub b_smooth_inc: Vec<S>,
    pub b_sentiment: Vec<S>,
    pub b_cprice_ema: Vec<S>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepObservables {
    pub credit_price_weighted: f64,
    pub credit_impact_pct: f64,
    pub credit_native_supply: f64,
    pub credit_staked_supply: f64,
    pub credit_raw_demand: f64,
    pub credit_net_demand: f64,
    pub credit_sd_ratio: f64,
    pub avg_market_rate_pct: f64,
    pub avg_utilization_pct: f64,
    pub total_bank_gold: f64,
    pub total_bank_staked: f64,
    pub top1_bank_staked: f64,
    pub total_bank_mcap: f64,
    pub top1_bank_mcap: f64,
    pub bank_bourse_share_pct: f64,
    pub total_stake_income_mo: f64,
    pub total_stake_loss_mo: f64,
    pub total_dividends_mo: f64,
    pub avg_stake_ratio_pct: f64,
}

impl SimState<f64> {
    pub fn n_vars(&self) -> usize {
        self.m_price.len() * 4 + self.b_gold.len() * 6
    }

    pub fn to_vec(&self) -> Vec<f64> {
        let mut v = Vec::with_capacity(self.n_vars());
        for i in 0..self.m_price.len() {
            v.push(self.m_price[i]);
            v.push(self.m_stock[i]);
            v.push(self.m_util_ema[i]);
            v.push(self.m_rate_ema[i]);
        }
        for i in 0..self.b_gold.len() {
            v.push(self.b_gold[i]);
            v.push(self.b_vault[i]);
            v.push(self.b_ratio[i]);
            v.push(self.b_smooth_inc[i]);
            v.push(self.b_sentiment[i]);
            v.push(self.b_cprice_ema[i]);
        }
        v
    }

    #[allow(dead_code)]
    pub fn from_vec(v: &[f64], n_m: usize, n_b: usize) -> Self {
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
        Self {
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

    pub fn state_names(env: &MacroEnv) -> Vec<String> {
        let mut out = Vec::with_capacity(env.markets.len() * 4 + env.banks.len() * 6);
        for m in &env.markets {
            out.push(format!("mkt:{}.price", m.name));
            out.push(format!("mkt:{}.stockpile", m.name));
            out.push(format!("mkt:{}.util_ema", m.name));
            out.push(format!("mkt:{}.rate_ema", m.name));
        }
        for b in &env.banks {
            out.push(format!("bank:{}.gold", b.name));
            out.push(format!("bank:{}.vault", b.name));
            out.push(format!("bank:{}.ratio", b.name));
            out.push(format!("bank:{}.smooth_inc", b.name));
            out.push(format!("bank:{}.sentiment", b.name));
            out.push(format!("bank:{}.cprice_ema", b.name));
        }
        out
    }

    pub fn lift_dual(&self) -> SimState<Dual64> {
        SimState {
            m_price: self.m_price.iter().map(|&x| Dual64::constant(x)).collect(),
            m_stock: self.m_stock.iter().map(|&x| Dual64::constant(x)).collect(),
            m_util_ema: self.m_util_ema.iter().map(|&x| Dual64::constant(x)).collect(),
            m_rate_ema: self.m_rate_ema.iter().map(|&x| Dual64::constant(x)).collect(),
            b_gold: self.b_gold.iter().map(|&x| Dual64::constant(x)).collect(),
            b_vault: self.b_vault.iter().map(|&x| Dual64::constant(x)).collect(),
            b_ratio: self.b_ratio.iter().map(|&x| Dual64::constant(x)).collect(),
            b_smooth_inc: self.b_smooth_inc.iter().map(|&x| Dual64::constant(x)).collect(),
            b_sentiment: self.b_sentiment.iter().map(|&x| Dual64::constant(x)).collect(),
            b_cprice_ema: self.b_cprice_ema.iter().map(|&x| Dual64::constant(x)).collect(),
        }
    }
}

/// Generic parameter bundle over `S: Scalar` so `step` differentiates with respect to ANY parameter!
#[derive(Clone, Debug)]
pub struct SimParams<S: Scalar> {
    pub base_price: S,
    pub monthly_price_change: S,
    pub min_price_impact: S,
    pub max_price_impact: S,
    pub quote_buffer: S,
    pub depth_half_supply: S,
    pub base_interest_rate: S,
    pub deficit_rate_max_add: S,
    pub deficit_rate_denom_add: S,
    pub surplus_rate_slope: S,
    pub surplus_rate_min_adj: S,
    pub min_market_rate: S,
    pub neg_demand_cap_frac: S,
    pub stockpile_taper_slope: S,

    pub denom_base: S,
    pub denom_vref_slope: S,
    pub rate_elast_ref: S,
    pub rate_elast_min: S,
    pub rate_elast_max: S,
    pub nim_factor: S,
    pub apr_cap: S,
    pub lev_age: [S; 6],
    pub eff_lev_max: S,
    pub ema_alpha: S,
    pub ai_continuous_enabled: S,
    pub ai_liq_buf_neutral: S,
    pub ai_liq_working_frac: S,
    pub ai_ratio_min: S,
    pub ai_ratio_max_calm: S,
    pub ai_util_threshold: S,
    pub ai_apr_per_lev_threshold: S,

    pub lev_risk_base: S,
    pub lev_risk_slope: S,
    pub lev_risk_min: S,
    pub lev_risk_max: S,
    pub ongoing_util_base: S,
    pub ongoing_util_slope: S,
    pub ongoing_rate_cap: S,
    pub subprime_util_thresh: S,
    pub subprime_rate_thresh: S,
    pub subprime_max_rate: S,
    pub alloc_risk_penalty_mult: S,

    pub income_ema_alpha: S,
    pub rf_anchor_credit_price: S,
    pub rf_base: S,
    pub equity_risk_premium: S,
    pub min_rg_spread: S,
    pub pe_min: S,
    pub pe_max: S,
    pub net_liq_cash_w: S,
    pub net_liq_vault_w: S,
    pub net_liq_loans_w: S,
    pub net_liq_bldg_w: S,
    pub ev_netliq_add_w: S,
    pub ev_netliq_floor_w: S,
    pub sentiment_reversion: S,
    pub sentiment_damping: S,

    pub base_payout_ratio: S,
    pub small_bank_cap_gold: S,
    pub small_bank_payout_cap: S,
    pub special_div_min_cap: S,
    pub special_div_start_months: S,
    pub special_div_ramp_months: S,
    pub liquid_cash_cap_frac: S,
    pub vault_draw_for_special: S,

    pub pm_output_mult: S,
    pub pm_input_mult: S,
    pub pm_tier_pe_counterbalance: S,
    pub pm_break_even_base_price: S,

    pub price_target_k: S,
    pub price_target_stock_w: S,
    pub pm_adopt_slope: S,
    pub pm_adopt_shift: S,
    pub trade_arb_strength: S,
    pub bank_capex_drain_mo: S,
    pub bank_non_staking_margin_mo: S,
}

impl<S: Scalar> SimParams<S> {
    pub fn from_params(p: &Params) -> Self {
        let c = S::from_f64;
        Self {
            base_price: c(p.credit.base_price),
            monthly_price_change: c(p.credit.monthly_price_change),
            min_price_impact: c(p.credit.min_price_impact),
            max_price_impact: c(p.credit.max_price_impact),
            quote_buffer: c(p.credit.quote_buffer),
            depth_half_supply: c(p.credit.depth_half_supply),
            base_interest_rate: c(p.credit.base_interest_rate),
            deficit_rate_max_add: c(p.credit.deficit_rate_max_add),
            deficit_rate_denom_add: c(p.credit.deficit_rate_denom_add),
            surplus_rate_slope: c(p.credit.surplus_rate_slope),
            surplus_rate_min_adj: c(p.credit.surplus_rate_min_adj),
            min_market_rate: c(p.credit.min_market_rate),
            neg_demand_cap_frac: c(p.credit.neg_demand_cap_frac),
            stockpile_taper_slope: c(p.credit.stockpile_taper_slope),

            denom_base: c(p.staking.denom_base),
            denom_vref_slope: c(p.staking.denom_vref_slope),
            rate_elast_ref: c(p.staking.rate_elast_ref),
            rate_elast_min: c(p.staking.rate_elast_min),
            rate_elast_max: c(p.staking.rate_elast_max),
            nim_factor: c(p.staking.nim_factor),
            apr_cap: c(p.staking.apr_cap),
            lev_age: [
                c(p.staking.lev_age1),
                c(p.staking.lev_age2),
                c(p.staking.lev_age3),
                c(p.staking.lev_age4),
                c(p.staking.lev_age5),
                c(p.staking.lev_age6),
            ],
            eff_lev_max: c(p.staking.eff_lev_max),
            ema_alpha: c(p.staking.ema_alpha),
            ai_continuous_enabled: c(p.staking.ai_continuous_enabled),
            ai_liq_buf_neutral: c(p.staking.ai_liq_buf_neutral),
            ai_liq_working_frac: c(p.staking.ai_liq_working_frac),
            ai_ratio_min: c(p.staking.ai_ratio_min),
            ai_ratio_max_calm: c(p.staking.ai_ratio_max_calm),
            ai_util_threshold: c(p.staking.ai_util_threshold),
            ai_apr_per_lev_threshold: c(p.staking.ai_apr_per_lev_threshold),

            lev_risk_base: c(p.crisis.lev_risk_base),
            lev_risk_slope: c(p.crisis.lev_risk_slope),
            lev_risk_min: c(p.crisis.lev_risk_min),
            lev_risk_max: c(p.crisis.lev_risk_max),
            ongoing_util_base: c(p.crisis.ongoing_util_base),
            ongoing_util_slope: c(p.crisis.ongoing_util_slope),
            ongoing_rate_cap: c(p.crisis.ongoing_rate_cap),
            subprime_util_thresh: c(p.crisis.subprime_util_thresh),
            subprime_rate_thresh: c(p.crisis.subprime_rate_thresh),
            subprime_max_rate: c(p.crisis.subprime_max_rate),
            alloc_risk_penalty_mult: c(p.crisis.alloc_risk_penalty_mult),

            income_ema_alpha: c(p.bourse.income_ema_alpha),
            rf_anchor_credit_price: c(p.bourse.rf_anchor_credit_price),
            rf_base: c(p.bourse.rf_base),
            equity_risk_premium: c(p.bourse.equity_risk_premium),
            min_rg_spread: c(p.bourse.min_rg_spread),
            pe_min: c(p.bourse.pe_min),
            pe_max: c(p.bourse.pe_max),
            net_liq_cash_w: c(p.bourse.net_liq_cash_w),
            net_liq_vault_w: c(p.bourse.net_liq_vault_w),
            net_liq_loans_w: c(p.bourse.net_liq_loans_w),
            net_liq_bldg_w: c(p.bourse.net_liq_bldg_w),
            ev_netliq_add_w: c(p.bourse.ev_netliq_add_w),
            ev_netliq_floor_w: c(p.bourse.ev_netliq_floor_w),
            sentiment_reversion: c(p.bourse.sentiment_reversion),
            sentiment_damping: c(p.bourse.sentiment_damping),

            base_payout_ratio: c(p.dividends.base_payout_ratio),
            small_bank_cap_gold: c(p.dividends.small_bank_cap_gold),
            small_bank_payout_cap: c(p.dividends.small_bank_payout_cap),
            special_div_min_cap: c(p.dividends.special_div_min_cap),
            special_div_start_months: c(p.dividends.special_div_start_months),
            special_div_ramp_months: c(p.dividends.special_div_ramp_months),
            liquid_cash_cap_frac: c(p.dividends.liquid_cash_cap_frac),
            vault_draw_for_special: c(p.dividends.vault_draw_for_special),

            pm_output_mult: c(p.financing_pm.output_mult),
            pm_input_mult: c(p.financing_pm.input_mult),
            pm_tier_pe_counterbalance: c(p.financing_pm.tier_pe_counterbalance),
            pm_break_even_base_price: c(p.financing_pm.break_even_base_price),

            price_target_k: c(p.engine_id.price_target_k),
            price_target_stock_w: c(p.engine_id.price_target_stock_w),
            pm_adopt_slope: c(p.engine_id.pm_adopt_slope),
            pm_adopt_shift: c(p.engine_id.pm_adopt_shift),
            trade_arb_strength: c(p.engine_id.trade_arb_strength),
            bank_capex_drain_mo: c(p.engine_id.bank_capex_drain_mo),
            bank_non_staking_margin_mo: c(p.engine_id.bank_non_staking_margin_mo),
        }
    }
}

impl SimParams<Dual64> {
    /// Seed `deriv = 1.0` on one named parameter key for exact `dF / dtheta_j`.
    pub fn seed_param_deriv(&mut self, key: &str) {
        let s = |field: &mut Dual64| field.deriv = 1.0;
        match key {
            "staking.denom_base" => s(&mut self.denom_base),
            "staking.denom_vref_slope" => s(&mut self.denom_vref_slope),
            "staking.rate_elast_min" => s(&mut self.rate_elast_min),
            "staking.rate_elast_max" => s(&mut self.rate_elast_max),
            "staking.nim_factor" => s(&mut self.nim_factor),
            "staking.apr_cap" => s(&mut self.apr_cap),
            "staking.lev_age6" => s(&mut self.lev_age[5]),
            "staking.ai_liq_buf_neutral" => s(&mut self.ai_liq_buf_neutral),
            "staking.ai_ratio_max_calm" => s(&mut self.ai_ratio_max_calm),
            "staking.ai_util_threshold" => s(&mut self.ai_util_threshold),
            "staking.ai_apr_per_lev_threshold" => s(&mut self.ai_apr_per_lev_threshold),
            "crisis.lev_risk_slope" => s(&mut self.lev_risk_slope),
            "crisis.lev_risk_max" => s(&mut self.lev_risk_max),
            "credit.depth_half_supply" => s(&mut self.depth_half_supply),
            "credit.base_interest_rate" => s(&mut self.base_interest_rate),
            "credit.neg_demand_cap_frac" => s(&mut self.neg_demand_cap_frac),
            "dividends.base_payout_ratio" => s(&mut self.base_payout_ratio),
            "dividends.special_div_start_months" => s(&mut self.special_div_start_months),
            "dividends.special_div_ramp_months" => s(&mut self.special_div_ramp_months),
            "dividends.liquid_cash_cap_frac" => s(&mut self.liquid_cash_cap_frac),
            "dividends.vault_draw_for_special" => s(&mut self.vault_draw_for_special),
            "bourse.rf_anchor_credit_price" => s(&mut self.rf_anchor_credit_price),
            "bourse.ev_netliq_add_w" => s(&mut self.ev_netliq_add_w),
            "financing_pm.output_mult" => s(&mut self.pm_output_mult),
            "financing_pm.tier_pe_counterbalance" => s(&mut self.pm_tier_pe_counterbalance),
            _ => {}
        }
    }
}

/// One monthly tick `x(t+1) = F(x(t); theta, u(t))` mirroring verbatim MnT-EU5 Pass 1 -> Pass 2 -> Pass 3 -> Valuation -> Dividends.
///
/// `smooth_tau`:
/// - `0.0`: exact piecewise EU5 formulas (used for forward simulation & Monte Carlo).
/// - `> 0.0` (e.g. `0.015`): C-infinity smooth relaxation for exact Dual64 Jacobians & optimization.
pub fn step<S: Scalar>(
    st: &SimState<S>,
    p: &SimParams<S>,
    env: &MacroEnv,
    smooth_tau: f64,
    crisis_shock_mult: &[f64], // length M (1.0 in deterministic mode)
) -> (SimState<S>, StepObservables) {
    let n_m = env.markets.len();
    let n_b = env.banks.len();
    let c = S::from_f64;
    let zero = c(0.0);
    let one = c(1.0);

    // Era-scaled capital-per-credit denominator: max(denom_base, denom_base + slope * V_ref)
    let cap_per_credit = (p.denom_base + p.denom_vref_slope * c(env.world_vref))
        .smax(p.denom_base, smooth_tau * 50.0);

    // --- 0. Endogenous Credit demand per market (Financed PM adoption + other demand) ---
    let mut m_raw_dem = vec![zero; n_m];
    for m in 0..n_m {
        let md = &env.markets[m];
        // Break-even Credit price for Financed PMs rises with PE and output_mult, countered by tier_pe_counterbalance & input_mult:
        // At 100% PE, 1.00x output, 1.00x tier -> ~10.02d.
        let eff_in_scale = (p.pm_tier_pe_counterbalance * p.pm_input_mult).smax(c(0.25), smooth_tau * 0.05);
        let be_price = p.pm_break_even_base_price * (c(md.avg_pe) * p.pm_output_mult) / eff_in_scale;
        // Smooth adoption fraction of potential Financed PMs; each active PM consumes `pm_input_mult` units of Credit!
        let adopt = (p.pm_adopt_slope * (be_price - st.m_price[m]) + p.pm_adopt_shift).sigmoid();
        let price_ratio = st.m_price[m] / p.base_price;
        let other_elast = (one - c(0.15) * (price_ratio - one).smax(zero, smooth_tau * 0.05))
            .sclamp(c(0.55), c(1.15), smooth_tau * 0.02);
        let q_pm = c(md.potential_pm_demand) * adopt * p.pm_input_mult;
        let q_other = c(md.base_other_demand) * other_elast;
        m_raw_dem[m] = (q_pm + q_other).smax(c(0.05), smooth_tau * 0.01);
    }

    // --- 1. Pass 1: Each bank allocates its locked staked vault across its branch markets ---
    let mut m_staked_gold = vec![zero; n_m];
    let mut m_staked_credit = vec![zero; n_m];
    let mut b_m_gold = vec![vec![zero; n_m]; n_b];
    let mut b_lev = vec![zero; n_b];

    for b in 0..n_b {
        let bd = &env.banks[b];
        let tier_idx = (bd.age_tier.clamp(1, 6) - 1) as usize;
        let lev = (p.lev_age[tier_idx] + c(bd.leverage_bonus)).smin(c(7.50), smooth_tau * 0.1);
        b_lev[b] = lev;

        // Compute allocation weights across markets
        let mut wts = vec![zero; n_m];
        let mut tot_wt = c(1e-6);
        for m in 0..n_m {
            let tw = bd.branch_weights[m];
            if tw <= 0.0 {
                continue;
            }
            let tw_c = c(tw.min(6.0));
            let dem_wt = m_raw_dem[m].smax(c(0.50), smooth_tau * 0.05);
            let u_ema = st.m_util_ema[m].sclamp(zero, one, smooth_tau * 0.01);
            let u2 = u_ema * u_ema + c(0.02);
            let r_ema = st.m_rate_ema[m].sclamp(c(0.01), c(0.50), smooth_tau * 0.005);
            let rfac = (r_ema / p.rate_elast_ref).smax(c(0.10), smooth_tau * 0.01);
            let r_prev = c(env.markets[m].ongoing_crisis_rate * crisis_shock_mult[m]);
            let rpen = (one - p.alloc_risk_penalty_mult * r_prev).sclamp(c(0.20), one, smooth_tau * 0.02);
            let w = (tw_c * dem_wt * u2 * rfac * rpen).smax(c(0.01), smooth_tau * 0.005);
            wts[m] = w;
            tot_wt = tot_wt + w;
        }

        let deployable = st.b_vault[b].smax(zero, smooth_tau * 5.0);
        for m in 0..n_m {
            if bd.branch_weights[m] <= 0.0 {
                continue;
            }
            let share = wts[m] / tot_wt;
            let g_alloc = deployable * share;
            b_m_gold[b][m] = g_alloc;

            // Rate-elastic fractional-reserve stretch: clamp(r_ema / 0.10, 0.65, 1.80)
            let r_ema = st.m_rate_ema[m].sclamp(c(0.01), c(0.50), smooth_tau * 0.005);
            let relast = (r_ema / p.rate_elast_ref).sclamp(p.rate_elast_min, p.rate_elast_max, smooth_tau * 0.02);
            let cr = g_alloc * lev * relast / cap_per_credit;

            // Scale cohort contribution by count / market multiplicity
            let scale = c(bd.count / env.markets[m].weight.max(1.0));
            m_staked_gold[m] = m_staked_gold[m] + g_alloc * scale;
            m_staked_credit[m] = m_staked_credit[m] + cr * scale;
        }
    }

    // --- 2. Pass 2: Market clearing, negative demand, interest rate, utilization, crisis risk ---
    let mut m_next_price = vec![zero; n_m];
    let mut m_next_stock = vec![zero; n_m];
    let mut m_next_util_ema = vec![zero; n_m];
    let mut m_next_rate_ema = vec![zero; n_m];
    let mut m_rate = vec![zero; n_m];
    let mut m_util = vec![zero; n_m];
    let mut m_r_ong = vec![zero; n_m];
    let mut m_r_slump = vec![zero; n_m];
    let mut m_net_dem = vec![zero; n_m];

    for m in 0..n_m {
        let md = &env.markets[m];
        let native = c(md.native_supply);
        let scred = m_staked_credit[m];
        let raw_dem = m_raw_dem[m];

        // Stockpile-tapered Credit injection & negative demand offset (capped at 90% of raw demand)
        let inject = (scred - p.stockpile_taper_slope * st.m_stock[m]).smax(zero, smooth_tau * 0.05);
        let neg_dem = scred.smin(raw_dem * p.neg_demand_cap_frac, smooth_tau * 0.05).smax(zero, smooth_tau * 0.01);
        let dem_net = (raw_dem - neg_dem).smax(c(0.01), smooth_tau * 0.01);
        m_net_dem[m] = dem_net;

        // Effective supply & lending quote
        let eff_sup = (native + scred).smax(c(0.01), smooth_tau * 0.01);
        let quote = ((raw_dem + p.quote_buffer) / (eff_sup + p.quote_buffer)).smax(c(0.01), smooth_tau * 0.01);

        // Exact MnT_credit interest rate curve (smoothly stitched at quote = 1 when smooth_tau > 0)
        let rate_def = p.base_interest_rate
            + (p.deficit_rate_max_add * (quote - one) / (quote + p.deficit_rate_denom_add))
                .sclamp(zero, p.deficit_rate_max_add, smooth_tau * 0.005);
        let depth = (eff_sup / (eff_sup + p.depth_half_supply)).sclamp(zero, one, smooth_tau * 0.01);
        let surp_adj = (p.surplus_rate_slope * (quote - one)).sclamp(p.surplus_rate_min_adj, zero, smooth_tau * 0.005);
        let rate_surp = (p.base_interest_rate + depth * surp_adj).smax(p.min_market_rate, smooth_tau * 0.002);
        let w_def = if smooth_tau <= 0.0 {
            if quote.val() > 1.0 { one } else { zero }
        } else {
            ((quote - one) / c(smooth_tau * 2.0)).sigmoid()
        };
        let r_m = w_def * rate_def + (one - w_def) * rate_surp;
        m_rate[m] = r_m;

        // Endogenous utilization
        let util = (raw_dem / eff_sup).sclamp(zero, one, smooth_tau * 0.01);
        m_util[m] = util;

        // EU5 NMarket price adjustment ODE:
        // Empirically identified EU5 ratio_max formula (R^2 = 0.83+ across 1,400+ market rows):
        //   imbalance = (dem_net - sup_for_price) / max(dem_net, sup_for_price, 0.10)
        // plus cross-market trade arbitrage coupling (`trade_arb_strength`) pulling prices toward world mean!
        let sup_for_price = native + p.price_target_stock_w * st.m_stock[m];
        let denom_p = dem_net.smax(sup_for_price, smooth_tau * 0.05).smax(c(0.10), smooth_tau * 0.01);
        let imbalance = (dem_net - sup_for_price) / denom_p;
        let raw_imp = p.price_target_k * imbalance;
        let target_imp = raw_imp.sclamp(p.min_price_impact, p.max_price_impact, smooth_tau * 0.02);
        let target_price = p.base_price * (one + target_imp);
        m_next_price[m] = st.m_price[m] + p.monthly_price_change * (target_price - st.m_price[m]);

        // Stockpile dynamics: accumulates net surplus + injection, decays toward cap
        let stock_cap = (eff_sup * c(4.0)).smax(c(1.0), smooth_tau * 0.1);
        let raw_stock = st.m_stock[m] + native + inject - raw_dem;
        m_next_stock[m] = raw_stock.sclamp(zero, stock_cap, smooth_tau * 0.1);

        // Update market EMAs (0.70 old + 0.30 new)
        m_next_util_ema[m] = (one - p.ema_alpha) * st.m_util_ema[m] + p.ema_alpha * util;
        m_next_rate_ema[m] = ((one - p.ema_alpha) * st.m_rate_ema[m] + p.ema_alpha * r_m)
            .sclamp(c(0.01), c(0.50), smooth_tau * 0.002);

        // Subprime reach-for-yield risk + ongoing crisis risk
        let rfy_u = ((p.subprime_util_thresh - util) / p.subprime_util_thresh).sclamp(zero, one, smooth_tau * 0.02);
        let rfy_r = ((p.subprime_rate_thresh - r_m) / c(0.035)).sclamp(zero, one, smooth_tau * 0.02);
        let r_subprime = rfy_u * rfy_r * p.subprime_max_rate;
        let r_ong = (c(md.ongoing_crisis_rate * crisis_shock_mult[m]) + r_subprime)
            .sclamp(zero, p.ongoing_rate_cap, smooth_tau * 0.001);
        m_r_ong[m] = r_ong;
        m_r_slump[m] = c(md.slump_hazard_rate * crisis_shock_mult[m]);
    }

    // --- 2b. Cross-market Credit trade arbitrage smoothing (exports from cheap staked hubs -> expensive unstaked markets) ---
    let mut sum_pw = zero;
    let mut sum_w = c(1e-6);
    for m in 0..n_m {
        let w = m_net_dem[m] * c(env.markets[m].weight);
        sum_pw = sum_pw + m_next_price[m] * w;
        sum_w = sum_w + w;
    }
    let world_mean_p = sum_pw / sum_w;
    for m in 0..n_m {
        m_next_price[m] = m_next_price[m] + p.trade_arb_strength * p.monthly_price_change * (world_mean_p - m_next_price[m]);
    }

    // --- 3. Pass 3: Bank yield, leveraged crisis write-downs, continuous AI ratio, dividends, Bourse valuation ---
    let mut b_next_gold = vec![zero; n_b];
    let mut b_next_vault = vec![zero; n_b];
    let mut b_next_ratio = vec![zero; n_b];
    let mut b_next_smooth = vec![zero; n_b];
    let mut b_next_sent = vec![zero; n_b];
    let mut b_next_cprice_ema = vec![zero; n_b];

    let mut tot_stk_inc = 0.0f64;
    let mut tot_stk_loss = 0.0f64;
    let mut tot_divs = 0.0f64;
    let mut tot_bank_mcap = 0.0f64;
    let mut top1_bank_mcap = 0.0f64;

    for b in 0..n_b {
        let bd = &env.banks[b];
        let lev = b_lev[b];
        let mut b_yield = zero;
        let mut b_loss = zero;
        let mut b_util_wsum = zero;
        let mut b_cprice_wsum = zero;
        let mut b_gold_wsum = c(1e-6);

        for m in 0..n_m {
            if bd.branch_weights[m] <= 0.0 {
                continue;
            }
            let g_alloc = b_m_gold[b][m];
            let r_ema_pre = st.m_rate_ema[m].sclamp(c(0.01), c(0.50), smooth_tau * 0.005);
            let relast = (r_ema_pre / p.rate_elast_ref).sclamp(p.rate_elast_min, p.rate_elast_max, smooth_tau * 0.02);
            let eff_lev = (lev * relast).sclamp(c(0.35), p.eff_lev_max, smooth_tau * 0.1);

            let eff_rate = m_rate[m].smax(c(0.01), smooth_tau * 0.002);
            let apr = (eff_rate * m_util[m] * p.nim_factor * eff_lev).sclamp(zero, p.apr_cap, smooth_tau * 0.005);
            let mo_yield = g_alloc * apr / c(12.0);
            b_yield = b_yield + mo_yield;

            let lev_risk = (p.lev_risk_base + p.lev_risk_slope * eff_lev)
                .sclamp(p.lev_risk_min, p.lev_risk_max, smooth_tau * 0.05);
            let ong_util_mult = (p.ongoing_util_base + p.ongoing_util_slope * m_util[m])
                .sclamp(c(0.50), one, smooth_tau * 0.02);
            let loss_ong = g_alloc * m_r_ong[m] * ong_util_mult * lev_risk;
            let loss_slump = g_alloc * m_r_slump[m] * lev_risk;
            let loss_run = g_alloc * c(env.markets[m].bank_run_rate * crisis_shock_mult[m]) * lev_risk;
            b_loss = b_loss + loss_ong + loss_slump + loss_run;

            b_util_wsum = b_util_wsum + g_alloc * m_util[m];
            b_cprice_wsum = b_cprice_wsum + g_alloc * m_next_price[m];
            b_gold_wsum = b_gold_wsum + g_alloc;
        }

        let tot_cap_bef = (st.b_gold[b] + st.b_vault[b]).smax(c(1.0), smooth_tau * 1.0);
        let b_loss_capped = b_loss.smin(tot_cap_bef, smooth_tau * 5.0).smax(zero, smooth_tau * 0.5);

        // Non-staking net operating cashflow: direct loan interest + branch income minus upkeep & surplus-funded capex.
        // Banks only spend heavy branch-construction capex when they have positive staking/operating surplus,
        // preventing artificial bleed-out in Ages 1-3 while saturating capex for Age 5-6 mega-banks.
        let capex_base = tot_cap_bef / (one + tot_cap_bef / c(25_000.0));
        let gross_op = b_yield + tot_cap_bef * p.bank_non_staking_margin_mo;
        let capex_spend = (capex_base * p.bank_capex_drain_mo).smin(gross_op.smax(zero, smooth_tau * 1.0) * c(0.85), smooth_tau * 2.0);
        let monthly_balance = gross_op - capex_spend - b_loss_capped;
        let pos_balance = monthly_balance.smax(zero, smooth_tau * 2.0);

        // Smoothed income EMA (0.75 / 0.25)
        let smooth_inc = (one - p.income_ema_alpha) * st.b_smooth_inc[b] + p.income_ema_alpha * pos_balance;
        b_next_smooth[b] = smooth_inc;

        // --- Dividends (Regular + Surplus Capital Recycling Special Dividend) ---
        // Small-bank retention floor (< 2000g -> capped at 15%)
        let w_small = if smooth_tau <= 0.0 {
            if tot_cap_bef.val() < p.small_bank_cap_gold.val() { one } else { zero }
        } else {
            ((p.small_bank_cap_gold - tot_cap_bef) / c(300.0)).sigmoid()
        };
        let eff_payout = w_small * p.small_bank_payout_cap.smin(c(bd.target_payout_ratio), smooth_tau * 0.02)
            + (one - w_small) * (p.base_payout_ratio * c(bd.target_payout_ratio / 0.50));
        let reg_div = pos_balance * eff_payout;

        // Special dividend when tot_cap > 4000 and reserve months > 60 (ramps 0 -> +100% of monthly_balance over 180 months)
        let res_months = tot_cap_bef / smooth_inc.smax(c(1.0), smooth_tau * 1.0);
        let spec_rate = ((res_months - p.special_div_start_months) / p.special_div_ramp_months)
            .sclamp(zero, one, smooth_tau * 0.03);
        let w_mature = if smooth_tau <= 0.0 {
            if tot_cap_bef.val() > p.special_div_min_cap.val() { one } else { zero }
        } else {
            ((tot_cap_bef - p.special_div_min_cap) / c(500.0)).sigmoid()
        };
        let spec_div = w_mature * pos_balance * spec_rate;
        let raw_div_pool = reg_div + spec_div;

        // Crucial engine cap (`MnT_stock_market_effects.txt:3916`): max 40% of liquid gold
        // (unless `vault_draw_for_special > 0` lets special dividends draw from total capital!).
        let cash_after_bal = (st.b_gold[b] + monthly_balance).smax(zero, smooth_tau * 5.0);
        let div_cap_base = cash_after_bal + p.vault_draw_for_special * st.b_vault[b];
        let div_pool = raw_div_pool.smin(div_cap_base * p.liquid_cash_cap_frac, smooth_tau * 2.0)
            .smax(zero, smooth_tau * 0.5);

        // Update total capital after net profit and dividends
        let tot_cap_aft = (tot_cap_bef + monthly_balance - div_pool).smax(c(10.0), smooth_tau * 1.0);

        // --- Pass 3c: Continuous AI Stake Ratio (vs legacy discrete mode) ---
        let avg_util = (b_util_wsum / b_gold_wsum).sclamp(zero, one, smooth_tau * 0.01);
        let net_apr = (b_yield - b_loss_capped) * c(12.0) / st.b_vault[b].smax(c(10.0), smooth_tau * 2.0);
        let net_apr_per_lev = net_apr / lev.smax(c(0.50), smooth_tau * 0.05);

        let liq_target = tot_cap_aft * p.ai_liq_working_frac + p.ai_liq_buf_neutral;
        let liq_ratio = ((tot_cap_aft - liq_target) / tot_cap_aft.smax(c(1000.0), smooth_tau * 20.0))
            .sclamp(c(0.50), p.ai_ratio_max_calm, smooth_tau * 0.02);
        let util_cap = (avg_util / p.ai_util_threshold).sclamp(p.ai_ratio_min, p.ai_ratio_max_calm, smooth_tau * 0.02);
        let apr_cap_r = (net_apr_per_lev / p.ai_apr_per_lev_threshold)
            .sclamp(p.ai_ratio_min, p.ai_ratio_max_calm, smooth_tau * 0.02);
        let mkt_cap_r = util_cap.smin(apr_cap_r, smooth_tau * 0.02);
        let cont_target = liq_ratio.smin(mkt_cap_r, smooth_tau * 0.02)
            .sclamp(p.ai_ratio_min, p.ai_ratio_max_calm, smooth_tau * 0.02);

        // Legacy discrete mode (pre-continuous commit): hovers around 50%..75% depending on util
        let disc_target = (c(0.50) + c(0.25) * ((avg_util - c(0.45)) * c(8.0)).sigmoid())
            .smin(p.ai_ratio_max_calm, smooth_tau * 0.02);
        let target_ratio = p.ai_continuous_enabled * cont_target + (one - p.ai_continuous_enabled) * disc_target;

        // Smooth 6-month rebalancing cadence (~1/6 per month toward target)
        let new_ratio = st.b_ratio[b] + c(0.25) * (target_ratio - st.b_ratio[b]);
        b_next_ratio[b] = new_ratio;

        // Rebalance locked vault vs liquid cash (exact conservation: gold + vault == tot_cap_aft)
        let target_vault = tot_cap_aft * new_ratio;
        let next_vault = (st.b_vault[b] + c(0.35) * (target_vault - st.b_vault[b]))
            .sclamp(zero, tot_cap_aft, smooth_tau * 5.0);
        let next_gold = (tot_cap_aft - next_vault).smax(zero, smooth_tau * 1.0);
        b_next_vault[b] = next_vault;
        b_next_gold[b] = next_gold;

        // --- Bourse Valuation (CAPM + Gordon DCF + Model-B EV) ---
        let local_cp = b_cprice_wsum / b_gold_wsum;
        let next_cp_ema = c(0.97) * st.b_cprice_ema[b] + c(0.03) * local_cp;
        b_next_cprice_ema[b] = next_cp_ema;

        let cheap_drift = c(0.02) * ((c(11.5) - local_cp) * c(1.5)).sigmoid();
        let next_sent = ((one - p.sentiment_reversion) * st.b_sentiment[b] + p.sentiment_reversion + cheap_drift)
            .sclamp(c(0.50), c(2.00), smooth_tau * 0.02);
        b_next_sent[b] = next_sent;

        // Risk-free rate r_f anchored at 13.5 Credit price
        let diff_cp = local_cp - p.rf_anchor_credit_price;
        let rf_low = p.rf_base - ((-diff_cp / p.rf_anchor_credit_price) * c(0.12)).sclamp(zero, c(0.06), smooth_tau * 0.005);
        let rf_hi = p.rf_base + ((diff_cp / p.rf_anchor_credit_price) * c(0.18)).sclamp(zero, c(0.16), smooth_tau * 0.005);
        let w_hi = if smooth_tau <= 0.0 {
            if diff_cp.val() > 0.0 { one } else { zero }
        } else {
            (diff_cp / c(0.5)).sigmoid()
        };
        let rf = (w_hi * rf_hi + (one - w_hi) * rf_low).sclamp(c(0.04), c(0.26), smooth_tau * 0.005);
        let r_eq = (rf + p.equity_risk_premium).sclamp(c(0.07), c(0.40), smooth_tau * 0.005);
        let g = ((pos_balance - smooth_inc) / smooth_inc.smax(c(0.5), smooth_tau * 0.5) * c(0.15))
            .sclamp(c(-0.04), c(0.05), smooth_tau * 0.005);
        let rg = (r_eq - g).smax(p.min_rg_spread, smooth_tau * 0.005);
        let pe = ((one + g) / rg).sclamp(p.pe_min, p.pe_max, smooth_tau * 0.1);

        let dcf = (smooth_inc * c(12.0) * pe).sclamp(zero, c(1e8), smooth_tau * 10.0);
        let net_liq = (next_gold * p.net_liq_cash_w
            + next_vault * p.net_liq_vault_w
            + c(bd.loans_receivable) * p.net_liq_loans_w
            + c(bd.building_nav) * p.net_liq_bldg_w)
            .smax(c(50.0), smooth_tau * 5.0);
        let intrinsic = (dcf + net_liq * p.ev_netliq_add_w)
            .smax(net_liq * p.ev_netliq_floor_w, smooth_tau * 10.0);
        let eff_sent = (one + p.sentiment_damping * (next_sent - one)).sclamp(c(0.55), c(1.70), smooth_tau * 0.02);
        let mcap = (intrinsic * eff_sent).val();

        tot_stk_inc += b_yield.val() * bd.count;
        tot_stk_loss += b_loss_capped.val() * bd.count;
        tot_divs += div_pool.val() * bd.count;
        tot_bank_mcap += mcap * bd.count;
        if mcap > top1_bank_mcap {
            top1_bank_mcap = mcap;
        }
    }

    // --- 4. Compute Observable Aggregates (f64) ---
    let mut sum_nat = 0.0;
    let mut sum_stk_cr = 0.0;
    let mut sum_raw_d = 0.0;
    let mut sum_net_d = 0.0;
    let mut w_price = 0.0;
    let mut w_rate = 0.0;
    let mut w_util = 0.0;
    for m in 0..n_m {
        let mw = env.markets[m].weight;
        let nd = m_net_dem[m].val() * mw;
        sum_nat += env.markets[m].native_supply * mw;
        sum_stk_cr += m_staked_credit[m].val() * mw;
        sum_raw_d += m_raw_dem[m].val() * mw;
        sum_net_d += nd;
        w_price += m_next_price[m].val() * nd;
        w_rate += m_rate[m].val() * m_raw_dem[m].val() * mw;
        w_util += m_util[m].val() * m_raw_dem[m].val() * mw;
    }
    let price_w = w_price / sum_net_d.max(0.01);
    let imp_pct = 100.0 * (price_w / p.base_price.val() - 1.0);

    let mut tot_gold = 0.0;
    let mut tot_stk = 0.0;
    let mut top1_stk = 0.0f64;
    let mut ratio_sum = 0.0;
    let mut cnt_sum = 0.0;
    for b in 0..n_b {
        let bc = env.banks[b].count;
        tot_gold += b_next_gold[b].val() * bc;
        tot_stk += b_next_vault[b].val() * bc;
        top1_stk = top1_stk.max(b_next_vault[b].val());
        ratio_sum += b_next_ratio[b].val() * bc;
        cnt_sum += bc;
    }
    let bank_share = if tot_bank_mcap + env.corp_mcap_total > 1.0 {
        100.0 * tot_bank_mcap / (tot_bank_mcap + env.corp_mcap_total)
    } else {
        0.0
    };

    let next_state = SimState {
        m_price: m_next_price,
        m_stock: m_next_stock,
        m_util_ema: m_next_util_ema,
        m_rate_ema: m_next_rate_ema,
        b_gold: b_next_gold,
        b_vault: b_next_vault,
        b_ratio: b_next_ratio,
        b_smooth_inc: b_next_smooth,
        b_sentiment: b_next_sent,
        b_cprice_ema: b_next_cprice_ema,
    };

    let obs = StepObservables {
        credit_price_weighted: price_w,
        credit_impact_pct: imp_pct,
        credit_native_supply: sum_nat,
        credit_staked_supply: sum_stk_cr,
        credit_raw_demand: sum_raw_d,
        credit_net_demand: sum_net_d,
        credit_sd_ratio: sum_nat / sum_net_d.max(0.01),
        avg_market_rate_pct: 100.0 * w_rate / sum_raw_d.max(0.01),
        avg_utilization_pct: 100.0 * w_util / sum_raw_d.max(0.01),
        total_bank_gold: tot_gold,
        total_bank_staked: tot_stk,
        top1_bank_staked: top1_stk,
        total_bank_mcap: tot_bank_mcap,
        top1_bank_mcap,
        bank_bourse_share_pct: bank_share,
        total_stake_income_mo: tot_stk_inc,
        total_stake_loss_mo: tot_stk_loss,
        total_dividends_mo: tot_divs,
        avg_stake_ratio_pct: 100.0 * ratio_sum / cnt_sum.max(1.0),
    };

    (next_state, obs)
}

/// Build the fast **5-Archetype Mixture** environment from any real `.eu5` save snapshot!
/// Crucially separates REAL STAKED HUBS (~22% of markets where banks actually own branches)
/// from UNSTAKED MARKETS (~78% of markets with zero bank branches, linked only via Credit trade arbitrage):
///   0: Tier-1 Staked Financial Hubs (top 35% of staked markets)
///   1: Tier-2 Staked Commercial Hubs (remaining 65% of staked markets)
///   2: Unstaked Major Regional Markets (top 25% of unstaked markets)
///   3: Unstaked Secondary Markets (middle 40% of unstaked markets)
///   4: Unstaked Frontier Markets (bottom 35% of unstaked markets)
/// Banks are grouped into 4 cohorts (Top-1 Mega Bank, Top-5 Major Banks, Mid Banks, Small Banks).
pub fn build_archetype_env(snap: &SaveSnapshot, p: &Params, age_tier: u8, avg_pe: f64) -> (MacroEnv, SimState<f64>) {
    let mut staked_mkts: Vec<_> = snap.markets.iter().filter(|m| m.liq_offset > 0.01).cloned().collect();
    let mut unstaked_mkts: Vec<_> = snap.markets.iter().filter(|m| m.liq_offset <= 0.01).cloned().collect();
    staked_mkts.sort_by(|a, b| b.raw_demand.partial_cmp(&a.raw_demand).unwrap_or(std::cmp::Ordering::Equal));
    unstaked_mkts.sort_by(|a, b| b.raw_demand.partial_cmp(&a.raw_demand).unwrap_or(std::cmp::Ordering::Equal));

    // Fallback if a save had zero staked markets
    if staked_mkts.is_empty() && !unstaked_mkts.is_empty() {
        let k = (unstaked_mkts.len() / 5).max(1);
        staked_mkts = unstaked_mkts.drain(0..k).collect();
    }

    let ns = staked_mkts.len();
    let nu = unstaked_mkts.len();
    let s_cut = (ns as f64 * 0.35).ceil() as usize;
    let u_cut1 = (nu as f64 * 0.25).ceil() as usize;
    let u_cut2 = (nu as f64 * 0.65).ceil() as usize;

    let groups: Vec<(&str, &[crate::save_parser::MarketSnapshot], f64, f64, f64)> = vec![
        ("StakedHub1", &staked_mkts[0..s_cut.min(ns)], 0.0014, 0.0018, 0.0005),
        ("StakedHub2", &staked_mkts[s_cut.min(ns)..ns], 0.0018, 0.0020, 0.0006),
        ("UnstakedMaj", &unstaked_mkts[0..u_cut1.min(nu)], 0.0020, 0.0018, 0.0005),
        ("UnstakedSec", &unstaked_mkts[u_cut1.min(nu)..u_cut2.min(nu)], 0.0022, 0.0015, 0.0004),
        ("UnstakedFrt", &unstaked_mkts[u_cut2.min(nu)..nu], 0.0018, 0.0010, 0.0003),
    ];

    let mut m_drivers = Vec::new();
    let mut m_price = Vec::new();
    let mut m_stock = Vec::new();
    let mut m_util = Vec::new();
    let mut m_rate = Vec::new();

    for (name, slice, ong, slump, run) in groups {
        if slice.is_empty() {
            continue;
        }
        let cnt = slice.len() as f64;
        let avg_sup = slice.iter().map(|m| m.supply).sum::<f64>() / cnt;
        let avg_raw = slice.iter().map(|m| m.raw_demand).sum::<f64>() / cnt;
        let avg_bldg = slice.iter().map(|m| m.building_demand).sum::<f64>() / cnt;
        let avg_p = slice.iter().map(|m| m.price).sum::<f64>() / cnt;
        let avg_stk = slice.iter().map(|m| m.stockpile).sum::<f64>() / cnt;
        let avg_eff = slice.iter().map(|m| m.eff_supply).sum::<f64>() / cnt;

        let eff_in_scale = (p.financing_pm.tier_pe_counterbalance * p.financing_pm.input_mult).max(0.25);
        let be = p.financing_pm.break_even_base_price * (avg_pe * p.financing_pm.output_mult) / eff_in_scale;
        let z = p.engine_id.pm_adopt_slope * (be - avg_p) + p.engine_id.pm_adopt_shift;
        let cur_adopt = (1.0 / (1.0 + (-z).exp())).clamp(0.08, 0.95);
        let pot_pm = avg_bldg / (cur_adopt * p.financing_pm.input_mult.max(0.1));
        let other_d = (avg_raw - avg_bldg).max(0.05);

        m_drivers.push(MarketDriver {
            name: name.to_string(),
            weight: cnt,
            native_supply: avg_sup,
            potential_pm_demand: pot_pm,
            base_other_demand: other_d,
            avg_pe,
            ongoing_crisis_rate: ong,
            slump_hazard_rate: slump,
            bank_run_rate: run,
            trade_share: avg_raw,
        });
        m_price.push(avg_p);
        m_stock.push(avg_stk);
        m_util.push((avg_raw / avg_eff.max(0.1)).clamp(0.05, 1.0));
        m_rate.push(0.10);
    }

    let n_m = m_drivers.len();
    let mut bks = snap.banks.clone();
    bks.sort_by(|a, b| {
        (b.gold + b.staked_capital)
            .partial_cmp(&(a.gold + a.staked_capital))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut b_drivers = Vec::new();
    let mut b_gold = Vec::new();
    let mut b_vault = Vec::new();
    let mut b_ratio = Vec::new();
    let mut b_smooth = Vec::new();
    let mut b_sent = Vec::new();
    let mut b_cp_ema = Vec::new();

    // Banks ONLY stake in StakedHub1 & StakedHub2 (indices 0 & 1); Unstaked markets (indices 2..4) have 0.0 branches!
    let cohort_defs: &[(&str, usize, usize, &[f64])] = &[
        ("Top1Bank", 0, 1, &[4.5, 2.5, 0.0, 0.0, 0.0]),
        ("MajorBanks", 1, 6, &[3.2, 2.2, 0.0, 0.0, 0.0]),
        ("MidBanks", 6, 20, &[1.8, 2.0, 0.0, 0.0, 0.0]),
        ("SmallBanks", 20, 200, &[0.8, 1.4, 0.0, 0.0, 0.0]),
    ];
    for &(name, lo, hi, br_pat) in cohort_defs {
        let hi_c = hi.min(bks.len());
        if lo >= hi_c {
            continue;
        }
        let sl = &bks[lo..hi_c];
        let cnt = sl.len() as f64;
        let g = sl.iter().map(|b| b.gold.max(10.0)).sum::<f64>() / cnt;
        let v = sl.iter().map(|b| b.staked_capital.max(0.0)).sum::<f64>() / cnt;
        let r = (sl.iter().map(|b| b.stake_ratio).sum::<f64>() / cnt).clamp(0.25, 0.99);
        let sm = (sl.iter().map(|b| b.smoothed_income.max(1.0)).sum::<f64>() / cnt).max(1.0);
        let se = (sl.iter().map(|b| b.sentiment).sum::<f64>() / cnt).clamp(0.6, 1.6);
        let loans = sl.iter().map(|b| b.loans_receivable).sum::<f64>() / cnt;
        let bnav = sl
            .iter()
            .map(|b| (b.nav - b.gold - b.staked_capital - b.loans_receivable).max(100.0))
            .sum::<f64>()
            / cnt;
        let mut bw = vec![0.0; n_m];
        for m in 0..n_m {
            bw[m] = br_pat[m.min(br_pat.len() - 1)];
        }
        b_drivers.push(BankDriver {
            name: name.to_string(),
            count: cnt,
            age_tier,
            leverage_bonus: 0.10,
            branch_weights: bw,
            loans_receivable: loans,
            building_nav: bnav,
            non_staking_margin: (loans * 0.065 / 12.0).min(1200.0),
            target_payout_ratio: 0.50,
        });
        b_gold.push(g);
        b_vault.push(v);
        b_ratio.push(r);
        b_smooth.push(sm);
        b_sent.push(se);
        b_cp_ema.push(snap.summary.credit_price_weighted);
    }

    let env = MacroEnv {
        year: snap.year as f64,
        world_vref: snap.world_vref,
        corp_mcap_total: snap.total_corp_mcap,
        markets: m_drivers,
        banks: b_drivers,
    };
    let state = SimState {
        m_price,
        m_stock,
        m_util_ema: m_util,
        m_rate_ema: m_rate,
        b_gold,
        b_vault,
        b_ratio,
        b_smooth_inc: b_smooth,
        b_sentiment: b_sent,
        b_cprice_ema: b_cp_ema,
    };
    (env, state)
}

/// Build the **Full-Map Real-Market Mode** loading EVERY active market (~120+) and bank cohort directly from a `.eu5` save!
pub fn build_fullmap_env(snap: &SaveSnapshot, p: &Params, age_tier: u8, avg_pe: f64) -> (MacroEnv, SimState<f64>) {
    let mut m_drivers = Vec::with_capacity(snap.markets.len());
    let mut m_price = Vec::with_capacity(snap.markets.len());
    let mut m_stock = Vec::with_capacity(snap.markets.len());
    let mut m_util = Vec::with_capacity(snap.markets.len());
    let mut m_rate = Vec::with_capacity(snap.markets.len());

    let be = p.financing_pm.break_even_base_price * (avg_pe * p.financing_pm.output_mult)
        / p.financing_pm.tier_pe_counterbalance.max(0.25);

    for m in &snap.markets {
        let z = p.engine_id.pm_adopt_slope * (be - m.price) + p.engine_id.pm_adopt_shift;
        let cur_adopt = (1.0 / (1.0 + (-z).exp())).clamp(0.08, 0.95);
        let pot_pm = m.building_demand / cur_adopt;
        let other_d = (m.raw_demand - m.building_demand).max(0.05);
        m_drivers.push(MarketDriver {
            name: format!("M{}", m.id),
            weight: 1.0,
            native_supply: m.supply,
            potential_pm_demand: pot_pm,
            base_other_demand: other_d,
            avg_pe,
            ongoing_crisis_rate: 0.0018,
            slump_hazard_rate: 0.0018,
            bank_run_rate: 0.0005,
            trade_share: m.raw_demand,
        });
        m_price.push(m.price);
        m_stock.push(m.stockpile);
        m_util.push((m.raw_demand / m.eff_supply.max(0.1)).clamp(0.05, 1.0));
        m_rate.push(0.10);
    }

    // Weight bank branch presence proportionally to where staking liquidity actually sits in the save!
    let n_m = snap.markets.len();
    let liq_weights: Vec<f64> = snap
        .markets
        .iter()
        .map(|m| {
            if m.liq_offset > 0.01 {
                (m.liq_offset.sqrt()).clamp(0.5, 6.0)
            } else {
                0.0
            }
        })
        .collect();
    let has_any_liq = liq_weights.iter().any(|&w| w > 0.0);

    let mut b_drivers = Vec::new();
    let mut b_gold = Vec::new();
    let mut b_vault = Vec::new();
    let mut b_ratio = Vec::new();
    let mut b_smooth = Vec::new();
    let mut b_sent = Vec::new();
    let mut b_cp_ema = Vec::new();

    for (idx, b) in snap.banks.iter().enumerate() {
        let mut bw = if has_any_liq {
            liq_weights.clone()
        } else {
            snap.markets.iter().map(|m| (m.raw_demand / 5.0).clamp(0.1, 4.0)).collect()
        };
        if bw.len() != n_m {
            bw.resize(n_m, 0.0);
        }
        b_drivers.push(BankDriver {
            name: format!("B{}_{}", idx, b.id),
            count: 1.0,
            age_tier,
            leverage_bonus: (b.leverage - p.leverage_for_age(age_tier)).clamp(0.0, 0.70),
            branch_weights: bw,
            loans_receivable: b.loans_receivable,
            building_nav: (b.nav - b.gold - b.staked_capital - b.loans_receivable).max(100.0),
            non_staking_margin: (b.loans_receivable * 0.065 / 12.0).min(1500.0),
            target_payout_ratio: 0.50,
        });
        b_gold.push(b.gold.max(10.0));
        b_vault.push(b.staked_capital.max(0.0));
        b_ratio.push(b.stake_ratio.clamp(0.25, 0.99));
        b_smooth.push(b.smoothed_income.max(1.0));
        b_sent.push(b.sentiment.clamp(0.6, 1.6));
        b_cp_ema.push(snap.summary.credit_price_weighted);
    }

    let env = MacroEnv {
        year: snap.year as f64,
        world_vref: snap.world_vref,
        corp_mcap_total: snap.total_corp_mcap,
        markets: m_drivers,
        banks: b_drivers,
    };
    let state = SimState {
        m_price,
        m_stock,
        m_util_ema: m_util,
        m_rate_ema: m_rate,
        b_gold,
        b_vault,
        b_ratio,
        b_smooth_inc: b_smooth,
        b_sentiment: b_sent,
        b_cprice_ema: b_cp_ema,
    };
    (env, state)
}

pub fn age_for_year(year: u32) -> (u8, f64) {
    match year {
        0..=1436 => (1, 1.00),
        1437..=1536 => (2, 1.08),
        1537..=1636 => (3, 1.22),
        1637..=1700 => (4, 1.38),
        1701..=1749 => (5, 1.52),
        _ => (6, 1.68),
    }
}

/// Interpolate MacroEnv smoothly between two calibrated save endpoints `(env0, env1)` at fraction `alpha in [0, 1]`.
pub fn lerp_env(e0: &MacroEnv, e1: &MacroEnv, alpha: f64) -> MacroEnv {
    let a = alpha.clamp(0.0, 1.0);
    let lerp = |x: f64, y: f64| x + a * (y - x);
    let n_m = e0.markets.len().min(e1.markets.len());
    let mut markets = Vec::with_capacity(n_m);
    for i in 0..n_m {
        markets.push(MarketDriver {
            name: e0.markets[i].name.clone(),
            weight: lerp(e0.markets[i].weight, e1.markets[i].weight),
            native_supply: lerp(e0.markets[i].native_supply, e1.markets[i].native_supply),
            potential_pm_demand: lerp(e0.markets[i].potential_pm_demand, e1.markets[i].potential_pm_demand),
            base_other_demand: lerp(e0.markets[i].base_other_demand, e1.markets[i].base_other_demand),
            avg_pe: lerp(e0.markets[i].avg_pe, e1.markets[i].avg_pe),
            ongoing_crisis_rate: lerp(e0.markets[i].ongoing_crisis_rate, e1.markets[i].ongoing_crisis_rate),
            slump_hazard_rate: lerp(e0.markets[i].slump_hazard_rate, e1.markets[i].slump_hazard_rate),
            bank_run_rate: lerp(e0.markets[i].bank_run_rate, e1.markets[i].bank_run_rate),
            trade_share: lerp(e0.markets[i].trade_share, e1.markets[i].trade_share),
        });
    }
    let n_b = e0.banks.len().min(e1.banks.len());
    let mut banks = Vec::with_capacity(n_b);
    for i in 0..n_b {
        let mut bw = Vec::with_capacity(n_m);
        for m in 0..n_m {
            bw.push(lerp(e0.banks[i].branch_weights[m], e1.banks[i].branch_weights[m]));
        }
        let age = if a < 0.5 { e0.banks[i].age_tier } else { e1.banks[i].age_tier };
        banks.push(BankDriver {
            name: e0.banks[i].name.clone(),
            count: lerp(e0.banks[i].count, e1.banks[i].count),
            age_tier: age,
            leverage_bonus: lerp(e0.banks[i].leverage_bonus, e1.banks[i].leverage_bonus),
            branch_weights: bw,
            loans_receivable: lerp(e0.banks[i].loans_receivable, e1.banks[i].loans_receivable),
            building_nav: lerp(e0.banks[i].building_nav, e1.banks[i].building_nav),
            non_staking_margin: lerp(e0.banks[i].non_staking_margin, e1.banks[i].non_staking_margin),
            target_payout_ratio: e0.banks[i].target_payout_ratio,
        });
    }
    MacroEnv {
        year: lerp(e0.year, e1.year),
        world_vref: lerp(e0.world_vref, e1.world_vref),
        corp_mcap_total: lerp(e0.corp_mcap_total, e1.corp_mcap_total),
        markets,
        banks,
    }
}
