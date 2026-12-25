use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Params {
    pub credit: CreditParams,
    pub staking: StakingParams,
    pub crisis: CrisisParams,
    pub bourse: BourseParams,
    pub dividends: DividendParams,
    pub financing_pm: FinancingPmParams,
    pub engine_id: EngineIdParams,
    pub orderbook: OrderbookParams,
    pub direct_loans: DirectLoanParams,
    pub state_bank: StateBankParams,
    pub charters: CharterParams,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreditParams {
    pub base_price: f64,
    pub monthly_price_change: f64,
    pub min_price_impact: f64,
    pub max_price_impact: f64,
    pub demand_elasticity_coeff: f64,
    pub demand_elasticity_floor: f64,
    pub quote_buffer: f64,
    pub depth_half_supply: f64,
    pub base_interest_rate: f64,
    pub deficit_rate_max_add: f64,
    pub deficit_rate_denom_add: f64,
    pub surplus_rate_slope: f64,
    pub surplus_rate_min_adj: f64,
    pub min_market_rate: f64,
    pub neg_demand_cap_frac: f64,
    pub stockpile_taper_slope: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StakingParams {
    pub denom_base: f64,
    pub denom_vref_slope: f64,
    pub rate_elast_ref: f64,
    pub rate_elast_min: f64,
    pub rate_elast_max: f64,
    pub nim_factor: f64,
    pub apr_cap: f64,
    pub lev_age1: f64,
    pub lev_age2: f64,
    pub lev_age3: f64,
    pub lev_age4: f64,
    pub lev_age5: f64,
    pub lev_age6: f64,
    pub eff_lev_max: f64,
    pub ema_alpha: f64,
    pub ai_continuous_enabled: f64,
    pub ai_liq_buf_neutral: f64,
    pub ai_liq_working_frac: f64,
    pub ai_ratio_min: f64,
    pub ai_ratio_max_calm: f64,
    pub ai_util_threshold: f64,
    pub ai_apr_per_lev_threshold: f64,
    pub rebalance_crisis_cap: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrisisParams {
    pub lev_risk_base: f64,
    pub lev_risk_slope: f64,
    pub lev_risk_min: f64,
    pub lev_risk_max: f64,
    pub ongoing_util_base: f64,
    pub ongoing_util_slope: f64,
    pub ongoing_rate_cap: f64,
    pub subprime_util_thresh: f64,
    pub subprime_rate_thresh: f64,
    pub subprime_max_rate: f64,
    pub alloc_risk_penalty_mult: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BourseParams {
    pub income_ema_alpha: f64,
    pub rf_anchor_credit_price: f64,
    pub rf_base: f64,
    pub equity_risk_premium: f64,
    pub distress_risk_premium: f64,
    pub min_rg_spread: f64,
    pub pe_min: f64,
    pub pe_max: f64,
    pub net_liq_cash_w: f64,
    pub net_liq_vault_w: f64,
    pub net_liq_loans_w: f64,
    pub net_liq_bldg_w: f64,
    pub ev_netliq_add_w: f64,
    pub ev_netliq_floor_w: f64,
    pub sentiment_reversion: f64,
    pub sentiment_damping: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DividendParams {
    pub base_payout_ratio: f64,
    pub small_bank_cap_gold: f64,
    pub small_bank_payout_cap: f64,
    pub special_div_min_cap: f64,
    pub special_div_start_months: f64,
    pub special_div_ramp_months: f64,
    pub liquid_cash_cap_frac: f64,
    pub vault_draw_for_special: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FinancingPmParams {
    pub output_mult: f64,
    pub input_mult: f64,
    pub tier_pe_counterbalance: f64,
    pub break_even_base_price: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EngineIdParams {
    pub price_target_k: f64,
    pub price_target_stock_w: f64,
    pub pm_adopt_slope: f64,
    pub pm_adopt_shift: f64,
    pub pm_share_of_demand: f64,
    pub trade_arb_strength: f64,
    pub bank_capex_drain_mo: f64,
    pub bank_non_staking_margin_mo: f64,
    pub bank_reinvest_branch_frac: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderbookParams {
    pub brokerage_fee_rate: f64,
    pub urgent_ask_min: f64,
    pub urgent_ask_max: f64,
    pub aggressive_bid_min: f64,
    pub aggressive_bid_max: f64,
    pub quiet_fair_drift: f64,
    pub bubble_burst_sent_thresh: f64,
    pub bubble_burst_post_sent: f64,
    pub bubble_burst_drop_min: f64,
    pub bubble_burst_drop_max: f64,
    pub crash_hangover_months: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DirectLoanParams {
    pub offer_min_rate: f64,
    pub offer_max_rate: f64,
    pub undercut_margin: f64,
    pub surplus_split: f64,
    pub refinance_markup: f64,
    pub refinance_min: f64,
    pub refinance_max: f64,
    pub world_soft_cap_late: f64,
    pub world_hard_cap_add: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateBankParams {
    pub bailout_base_weight: f64,
    pub bailout_crisis_add: f64,
    pub merge_base_weight: f64,
    pub merge_crisis_add: f64,
    pub bailout_patron_min_gold: f64,
    pub bailout_bank_cap_thresh: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CharterParams {
    pub bank_opinion_div: f64,
    pub bank_base_reluctance: f64,
    pub bank_deficit_bonus: f64,
    pub bank_loan_war_bonus: f64,
    pub bank_charter_cap_count: f64,
    pub native_ai_offer_blocked: f64,
}

/// The high-leverage tunable parameters exposed to Jacobian sensitivity (`dx*/dtheta`) and optimizer.
pub const SENSITIVITY_KEYS: &[&str] = &[
    "staking.denom_base",
    "staking.denom_vref_slope",
    "staking.rate_elast_min",
    "staking.rate_elast_max",
    "staking.nim_factor",
    "staking.apr_cap",
    "staking.lev_age6",
    "staking.ai_liq_buf_neutral",
    "staking.ai_ratio_max_calm",
    "staking.ai_util_threshold",
    "staking.ai_apr_per_lev_threshold",
    "crisis.lev_risk_slope",
    "crisis.lev_risk_max",
    "credit.depth_half_supply",
    "credit.base_interest_rate",
    "credit.neg_demand_cap_frac",
    "dividends.base_payout_ratio",
    "dividends.special_div_start_months",
    "dividends.special_div_ramp_months",
    "dividends.liquid_cash_cap_frac",
    "dividends.vault_draw_for_special",
    "bourse.rf_anchor_credit_price",
    "bourse.ev_netliq_add_w",
    "financing_pm.output_mult",
    "financing_pm.tier_pe_counterbalance",
];

impl Params {
    pub fn load(path: &Path) -> Result<Self> {
        let s = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read params file {}", path.display()))?;
        let p: Self = toml::from_str(&s).context("failed to parse params.toml")?;
        Ok(p)
    }

    #[allow(dead_code)]
    pub fn save(&self, path: &Path) -> Result<()> {
        let s = toml::to_string_pretty(self)?;
        std::fs::write(path, s)?;
        Ok(())
    }

    pub fn leverage_for_age(&self, age: u8) -> f64 {
        match age {
            1 => self.staking.lev_age1,
            2 => self.staking.lev_age2,
            3 => self.staking.lev_age3,
            4 => self.staking.lev_age4,
            5 => self.staking.lev_age5,
            _ => self.staking.lev_age6,
        }
    }

    pub fn get_key(&self, key: &str) -> Result<f64> {
        let v = match key {
            "credit.base_price" => self.credit.base_price,
            "credit.monthly_price_change" => self.credit.monthly_price_change,
            "credit.min_price_impact" => self.credit.min_price_impact,
            "credit.max_price_impact" => self.credit.max_price_impact,
            "credit.demand_elasticity_coeff" => self.credit.demand_elasticity_coeff,
            "credit.demand_elasticity_floor" => self.credit.demand_elasticity_floor,
            "credit.quote_buffer" => self.credit.quote_buffer,
            "credit.depth_half_supply" => self.credit.depth_half_supply,
            "credit.base_interest_rate" => self.credit.base_interest_rate,
            "credit.deficit_rate_max_add" => self.credit.deficit_rate_max_add,
            "credit.deficit_rate_denom_add" => self.credit.deficit_rate_denom_add,
            "credit.surplus_rate_slope" => self.credit.surplus_rate_slope,
            "credit.surplus_rate_min_adj" => self.credit.surplus_rate_min_adj,
            "credit.min_market_rate" => self.credit.min_market_rate,
            "credit.neg_demand_cap_frac" => self.credit.neg_demand_cap_frac,
            "credit.stockpile_taper_slope" => self.credit.stockpile_taper_slope,
            "staking.denom_base" => self.staking.denom_base,
            "staking.denom_vref_slope" => self.staking.denom_vref_slope,
            "staking.rate_elast_ref" => self.staking.rate_elast_ref,
            "staking.rate_elast_min" => self.staking.rate_elast_min,
            "staking.rate_elast_max" => self.staking.rate_elast_max,
            "staking.nim_factor" => self.staking.nim_factor,
            "staking.apr_cap" => self.staking.apr_cap,
            "staking.lev_age1" => self.staking.lev_age1,
            "staking.lev_age2" => self.staking.lev_age2,
            "staking.lev_age3" => self.staking.lev_age3,
            "staking.lev_age4" => self.staking.lev_age4,
            "staking.lev_age5" => self.staking.lev_age5,
            "staking.lev_age6" => self.staking.lev_age6,
            "staking.eff_lev_max" => self.staking.eff_lev_max,
            "staking.ema_alpha" => self.staking.ema_alpha,
            "staking.ai_continuous_enabled" => self.staking.ai_continuous_enabled,
            "staking.ai_liq_buf_neutral" => self.staking.ai_liq_buf_neutral,
            "staking.ai_liq_working_frac" => self.staking.ai_liq_working_frac,
            "staking.ai_ratio_min" => self.staking.ai_ratio_min,
            "staking.ai_ratio_max_calm" => self.staking.ai_ratio_max_calm,
            "staking.ai_util_threshold" => self.staking.ai_util_threshold,
            "staking.ai_apr_per_lev_threshold" => self.staking.ai_apr_per_lev_threshold,
            "staking.rebalance_crisis_cap" => self.staking.rebalance_crisis_cap,
            "crisis.lev_risk_base" => self.crisis.lev_risk_base,
            "crisis.lev_risk_slope" => self.crisis.lev_risk_slope,
            "crisis.lev_risk_min" => self.crisis.lev_risk_min,
            "crisis.lev_risk_max" => self.crisis.lev_risk_max,
            "crisis.ongoing_util_base" => self.crisis.ongoing_util_base,
            "crisis.ongoing_util_slope" => self.crisis.ongoing_util_slope,
            "crisis.ongoing_rate_cap" => self.crisis.ongoing_rate_cap,
            "crisis.subprime_util_thresh" => self.crisis.subprime_util_thresh,
            "crisis.subprime_rate_thresh" => self.crisis.subprime_rate_thresh,
            "crisis.subprime_max_rate" => self.crisis.subprime_max_rate,
            "crisis.alloc_risk_penalty_mult" => self.crisis.alloc_risk_penalty_mult,
            "bourse.income_ema_alpha" => self.bourse.income_ema_alpha,
            "bourse.rf_anchor_credit_price" => self.bourse.rf_anchor_credit_price,
            "bourse.rf_base" => self.bourse.rf_base,
            "bourse.equity_risk_premium" => self.bourse.equity_risk_premium,
            "bourse.distress_risk_premium" => self.bourse.distress_risk_premium,
            "bourse.min_rg_spread" => self.bourse.min_rg_spread,
            "bourse.pe_min" => self.bourse.pe_min,
            "bourse.pe_max" => self.bourse.pe_max,
            "bourse.net_liq_cash_w" => self.bourse.net_liq_cash_w,
            "bourse.net_liq_vault_w" => self.bourse.net_liq_vault_w,
            "bourse.net_liq_loans_w" => self.bourse.net_liq_loans_w,
            "bourse.net_liq_bldg_w" => self.bourse.net_liq_bldg_w,
            "bourse.ev_netliq_add_w" => self.bourse.ev_netliq_add_w,
            "bourse.ev_netliq_floor_w" => self.bourse.ev_netliq_floor_w,
            "bourse.sentiment_reversion" => self.bourse.sentiment_reversion,
            "bourse.sentiment_damping" => self.bourse.sentiment_damping,
            "dividends.base_payout_ratio" => self.dividends.base_payout_ratio,
            "dividends.small_bank_cap_gold" => self.dividends.small_bank_cap_gold,
            "dividends.small_bank_payout_cap" => self.dividends.small_bank_payout_cap,
            "dividends.special_div_min_cap" => self.dividends.special_div_min_cap,
            "dividends.special_div_start_months" => self.dividends.special_div_start_months,
            "dividends.special_div_ramp_months" => self.dividends.special_div_ramp_months,
            "dividends.liquid_cash_cap_frac" => self.dividends.liquid_cash_cap_frac,
            "dividends.vault_draw_for_special" => self.dividends.vault_draw_for_special,
            "financing_pm.output_mult" => self.financing_pm.output_mult,
            "financing_pm.input_mult" => self.financing_pm.input_mult,
            "financing_pm.tier_pe_counterbalance" => self.financing_pm.tier_pe_counterbalance,
            "financing_pm.break_even_base_price" => self.financing_pm.break_even_base_price,
            "engine_id.price_target_k" => self.engine_id.price_target_k,
            "engine_id.price_target_stock_w" => self.engine_id.price_target_stock_w,
            "engine_id.pm_adopt_slope" => self.engine_id.pm_adopt_slope,
            "engine_id.pm_adopt_shift" => self.engine_id.pm_adopt_shift,
            "engine_id.pm_share_of_demand" => self.engine_id.pm_share_of_demand,
            "engine_id.trade_arb_strength" => self.engine_id.trade_arb_strength,
            "engine_id.bank_capex_drain_mo" => self.engine_id.bank_capex_drain_mo,
            "engine_id.bank_non_staking_margin_mo" => self.engine_id.bank_non_staking_margin_mo,
            "engine_id.bank_reinvest_branch_frac" => self.engine_id.bank_reinvest_branch_frac,
            "orderbook.brokerage_fee_rate" => self.orderbook.brokerage_fee_rate,
            "orderbook.urgent_ask_min" => self.orderbook.urgent_ask_min,
            "orderbook.urgent_ask_max" => self.orderbook.urgent_ask_max,
            "orderbook.aggressive_bid_min" => self.orderbook.aggressive_bid_min,
            "orderbook.aggressive_bid_max" => self.orderbook.aggressive_bid_max,
            "orderbook.quiet_fair_drift" => self.orderbook.quiet_fair_drift,
            "orderbook.bubble_burst_sent_thresh" => self.orderbook.bubble_burst_sent_thresh,
            "orderbook.bubble_burst_post_sent" => self.orderbook.bubble_burst_post_sent,
            "orderbook.bubble_burst_drop_min" => self.orderbook.bubble_burst_drop_min,
            "orderbook.bubble_burst_drop_max" => self.orderbook.bubble_burst_drop_max,
            "orderbook.crash_hangover_months" => self.orderbook.crash_hangover_months,
            "direct_loans.offer_min_rate" => self.direct_loans.offer_min_rate,
            "direct_loans.offer_max_rate" => self.direct_loans.offer_max_rate,
            "direct_loans.undercut_margin" => self.direct_loans.undercut_margin,
            "direct_loans.surplus_split" => self.direct_loans.surplus_split,
            "direct_loans.refinance_markup" => self.direct_loans.refinance_markup,
            "direct_loans.refinance_min" => self.direct_loans.refinance_min,
            "direct_loans.refinance_max" => self.direct_loans.refinance_max,
            "direct_loans.world_soft_cap_late" => self.direct_loans.world_soft_cap_late,
            "direct_loans.world_hard_cap_add" => self.direct_loans.world_hard_cap_add,
            "state_bank.bailout_base_weight" => self.state_bank.bailout_base_weight,
            "state_bank.bailout_crisis_add" => self.state_bank.bailout_crisis_add,
            "state_bank.merge_base_weight" => self.state_bank.merge_base_weight,
            "state_bank.merge_crisis_add" => self.state_bank.merge_crisis_add,
            "state_bank.bailout_patron_min_gold" => self.state_bank.bailout_patron_min_gold,
            "state_bank.bailout_bank_cap_thresh" => self.state_bank.bailout_bank_cap_thresh,
            "charters.bank_opinion_div" => self.charters.bank_opinion_div,
            "charters.bank_base_reluctance" => self.charters.bank_base_reluctance,
            "charters.bank_deficit_bonus" => self.charters.bank_deficit_bonus,
            "charters.bank_loan_war_bonus" => self.charters.bank_loan_war_bonus,
            "charters.bank_charter_cap_count" => self.charters.bank_charter_cap_count,
            "charters.native_ai_offer_blocked" => self.charters.native_ai_offer_blocked,
            _ => bail!("unknown parameter key: {}", key),
        };
        Ok(v)
    }

    pub fn set_key(&mut self, key: &str, v: f64) -> Result<()> {
        match key {
            "credit.base_price" => self.credit.base_price = v,
            "credit.monthly_price_change" => self.credit.monthly_price_change = v,
            "credit.min_price_impact" => self.credit.min_price_impact = v,
            "credit.max_price_impact" => self.credit.max_price_impact = v,
            "credit.demand_elasticity_coeff" => self.credit.demand_elasticity_coeff = v,
            "credit.demand_elasticity_floor" => self.credit.demand_elasticity_floor = v,
            "credit.quote_buffer" => self.credit.quote_buffer = v,
            "credit.depth_half_supply" => self.credit.depth_half_supply = v,
            "credit.base_interest_rate" => self.credit.base_interest_rate = v,
            "credit.deficit_rate_max_add" => self.credit.deficit_rate_max_add = v,
            "credit.deficit_rate_denom_add" => self.credit.deficit_rate_denom_add = v,
            "credit.surplus_rate_slope" => self.credit.surplus_rate_slope = v,
            "credit.surplus_rate_min_adj" => self.credit.surplus_rate_min_adj = v,
            "credit.min_market_rate" => self.credit.min_market_rate = v,
            "credit.neg_demand_cap_frac" => self.credit.neg_demand_cap_frac = v,
            "credit.stockpile_taper_slope" => self.credit.stockpile_taper_slope = v,
            "staking.denom_base" => self.staking.denom_base = v,
            "staking.denom_vref_slope" => self.staking.denom_vref_slope = v,
            "staking.rate_elast_ref" => self.staking.rate_elast_ref = v,
            "staking.rate_elast_min" => self.staking.rate_elast_min = v,
            "staking.rate_elast_max" => self.staking.rate_elast_max = v,
            "staking.nim_factor" => self.staking.nim_factor = v,
            "staking.apr_cap" => self.staking.apr_cap = v,
            "staking.lev_age1" => self.staking.lev_age1 = v,
            "staking.lev_age2" => self.staking.lev_age2 = v,
            "staking.lev_age3" => self.staking.lev_age3 = v,
            "staking.lev_age4" => self.staking.lev_age4 = v,
            "staking.lev_age5" => self.staking.lev_age5 = v,
            "staking.lev_age6" => self.staking.lev_age6 = v,
            "staking.eff_lev_max" => self.staking.eff_lev_max = v,
            "staking.ema_alpha" => self.staking.ema_alpha = v,
            "staking.ai_continuous_enabled" => self.staking.ai_continuous_enabled = v,
            "staking.ai_liq_buf_neutral" => self.staking.ai_liq_buf_neutral = v,
            "staking.ai_liq_working_frac" => self.staking.ai_liq_working_frac = v,
            "staking.ai_ratio_min" => self.staking.ai_ratio_min = v,
            "staking.ai_ratio_max_calm" => self.staking.ai_ratio_max_calm = v,
            "staking.ai_util_threshold" => self.staking.ai_util_threshold = v,
            "staking.ai_apr_per_lev_threshold" => self.staking.ai_apr_per_lev_threshold = v,
            "staking.rebalance_crisis_cap" => self.staking.rebalance_crisis_cap = v,
            "crisis.lev_risk_base" => self.crisis.lev_risk_base = v,
            "crisis.lev_risk_slope" => self.crisis.lev_risk_slope = v,
            "crisis.lev_risk_min" => self.crisis.lev_risk_min = v,
            "crisis.lev_risk_max" => self.crisis.lev_risk_max = v,
            "crisis.ongoing_util_base" => self.crisis.ongoing_util_base = v,
            "crisis.ongoing_util_slope" => self.crisis.ongoing_util_slope = v,
            "crisis.ongoing_rate_cap" => self.crisis.ongoing_rate_cap = v,
            "crisis.subprime_util_thresh" => self.crisis.subprime_util_thresh = v,
            "crisis.subprime_rate_thresh" => self.crisis.subprime_rate_thresh = v,
            "crisis.subprime_max_rate" => self.crisis.subprime_max_rate = v,
            "crisis.alloc_risk_penalty_mult" => self.crisis.alloc_risk_penalty_mult = v,
            "bourse.income_ema_alpha" => self.bourse.income_ema_alpha = v,
            "bourse.rf_anchor_credit_price" => self.bourse.rf_anchor_credit_price = v,
            "bourse.rf_base" => self.bourse.rf_base = v,
            "bourse.equity_risk_premium" => self.bourse.equity_risk_premium = v,
            "bourse.distress_risk_premium" => self.bourse.distress_risk_premium = v,
            "bourse.min_rg_spread" => self.bourse.min_rg_spread = v,
            "bourse.pe_min" => self.bourse.pe_min = v,
            "bourse.pe_max" => self.bourse.pe_max = v,
            "bourse.net_liq_cash_w" => self.bourse.net_liq_cash_w = v,
            "bourse.net_liq_vault_w" => self.bourse.net_liq_vault_w = v,
            "bourse.net_liq_loans_w" => self.bourse.net_liq_loans_w = v,
            "bourse.net_liq_bldg_w" => self.bourse.net_liq_bldg_w = v,
            "bourse.ev_netliq_add_w" => self.bourse.ev_netliq_add_w = v,
            "bourse.ev_netliq_floor_w" => self.bourse.ev_netliq_floor_w = v,
            "bourse.sentiment_reversion" => self.bourse.sentiment_reversion = v,
            "bourse.sentiment_damping" => self.bourse.sentiment_damping = v,
            "dividends.base_payout_ratio" => self.dividends.base_payout_ratio = v,
            "dividends.small_bank_cap_gold" => self.dividends.small_bank_cap_gold = v,
            "dividends.small_bank_payout_cap" => self.dividends.small_bank_payout_cap = v,
            "dividends.special_div_min_cap" => self.dividends.special_div_min_cap = v,
            "dividends.special_div_start_months" => self.dividends.special_div_start_months = v,
            "dividends.special_div_ramp_months" => self.dividends.special_div_ramp_months = v,
            "dividends.liquid_cash_cap_frac" => self.dividends.liquid_cash_cap_frac = v,
            "dividends.vault_draw_for_special" => self.dividends.vault_draw_for_special = v,
            "financing_pm.output_mult" => self.financing_pm.output_mult = v,
            "financing_pm.input_mult" => self.financing_pm.input_mult = v,
            "financing_pm.tier_pe_counterbalance" => self.financing_pm.tier_pe_counterbalance = v,
            "financing_pm.break_even_base_price" => self.financing_pm.break_even_base_price = v,
            "engine_id.price_target_k" => self.engine_id.price_target_k = v,
            "engine_id.price_target_stock_w" => self.engine_id.price_target_stock_w = v,
            "engine_id.pm_adopt_slope" => self.engine_id.pm_adopt_slope = v,
            "engine_id.pm_adopt_shift" => self.engine_id.pm_adopt_shift = v,
            "engine_id.pm_share_of_demand" => self.engine_id.pm_share_of_demand = v,
            "engine_id.trade_arb_strength" => self.engine_id.trade_arb_strength = v,
            "engine_id.bank_capex_drain_mo" => self.engine_id.bank_capex_drain_mo = v,
            "engine_id.bank_non_staking_margin_mo" => self.engine_id.bank_non_staking_margin_mo = v,
            "engine_id.bank_reinvest_branch_frac" => self.engine_id.bank_reinvest_branch_frac = v,
            "orderbook.brokerage_fee_rate" => self.orderbook.brokerage_fee_rate = v,
            "orderbook.urgent_ask_min" => self.orderbook.urgent_ask_min = v,
            "orderbook.urgent_ask_max" => self.orderbook.urgent_ask_max = v,
            "orderbook.aggressive_bid_min" => self.orderbook.aggressive_bid_min = v,
            "orderbook.aggressive_bid_max" => self.orderbook.aggressive_bid_max = v,
            "orderbook.quiet_fair_drift" => self.orderbook.quiet_fair_drift = v,
            "orderbook.bubble_burst_sent_thresh" => self.orderbook.bubble_burst_sent_thresh = v,
            "orderbook.bubble_burst_post_sent" => self.orderbook.bubble_burst_post_sent = v,
            "orderbook.bubble_burst_drop_min" => self.orderbook.bubble_burst_drop_min = v,
            "orderbook.bubble_burst_drop_max" => self.orderbook.bubble_burst_drop_max = v,
            "orderbook.crash_hangover_months" => self.orderbook.crash_hangover_months = v,
            "direct_loans.offer_min_rate" => self.direct_loans.offer_min_rate = v,
            "direct_loans.offer_max_rate" => self.direct_loans.offer_max_rate = v,
            "direct_loans.undercut_margin" => self.direct_loans.undercut_margin = v,
            "direct_loans.surplus_split" => self.direct_loans.surplus_split = v,
            "direct_loans.refinance_markup" => self.direct_loans.refinance_markup = v,
            "direct_loans.refinance_min" => self.direct_loans.refinance_min = v,
            "direct_loans.refinance_max" => self.direct_loans.refinance_max = v,
            "direct_loans.world_soft_cap_late" => self.direct_loans.world_soft_cap_late = v,
            "direct_loans.world_hard_cap_add" => self.direct_loans.world_hard_cap_add = v,
            "state_bank.bailout_base_weight" => self.state_bank.bailout_base_weight = v,
            "state_bank.bailout_crisis_add" => self.state_bank.bailout_crisis_add = v,
            "state_bank.merge_base_weight" => self.state_bank.merge_base_weight = v,
            "state_bank.merge_crisis_add" => self.state_bank.merge_crisis_add = v,
            "state_bank.bailout_patron_min_gold" => self.state_bank.bailout_patron_min_gold = v,
            "state_bank.bailout_bank_cap_thresh" => self.state_bank.bailout_bank_cap_thresh = v,
            "charters.bank_opinion_div" => self.charters.bank_opinion_div = v,
            "charters.bank_base_reluctance" => self.charters.bank_base_reluctance = v,
            "charters.bank_deficit_bonus" => self.charters.bank_deficit_bonus = v,
            "charters.bank_loan_war_bonus" => self.charters.bank_loan_war_bonus = v,
            "charters.bank_charter_cap_count" => self.charters.bank_charter_cap_count = v,
            "charters.native_ai_offer_blocked" => self.charters.native_ai_offer_blocked = v,
            _ => bail!("unknown parameter key: {}", key),
        }
        Ok(())
    }

    /// Historical commit presets matching our real headless EU5 A/B test runs!
    pub fn apply_commit_preset(&mut self, preset: &str) -> Result<()> {
        match preset {
            // Current 4e1b68fc (default params.toml)
            "4e1b68fc" | "current" => {}
            // 5c070de4 Control: pre-rework (no rate elasticity, discrete staking, old 1.00x Financed PMs, lower leverage)
            "5c070de4" | "control" => {
                self.staking.denom_base = 2200.0;
                self.staking.denom_vref_slope = 0.50;
                self.staking.rate_elast_min = 1.0;
                self.staking.rate_elast_max = 1.0;
                self.staking.ai_continuous_enabled = 0.0;
                self.staking.ai_ratio_max_calm = 0.75;
                self.staking.lev_age3 = 1.50;
                self.staking.lev_age4 = 2.20;
                self.staking.lev_age5 = 3.20;
                self.staking.lev_age6 = 4.20;
                self.financing_pm.output_mult = 1.00;
                self.financing_pm.tier_pe_counterbalance = 1.00;
            }
            // sand_glass (4aa66b03 + sand/glass): discrete staking, higher legacy APR/yield before nim/apr nerf
            "sand_glass" | "4aa66b03" => {
                self.staking.denom_base = 1200.0;
                self.staking.rate_elast_min = 1.0;
                self.staking.rate_elast_max = 1.0;
                self.staking.apr_cap = 0.22;
                self.staking.ai_continuous_enabled = 0.0;
                self.staking.ai_ratio_max_calm = 0.85;
                self.financing_pm.output_mult = 1.00;
                self.financing_pm.tier_pe_counterbalance = 1.00;
            }
            // continuous: continuous staking enabled (up to 99%), pre-nerf APR cap, 1.00x Financed PMs
            "continuous" => {
                self.staking.denom_base = 1400.0;
                self.staking.rate_elast_min = 1.0;
                self.staking.rate_elast_max = 1.0;
                self.staking.apr_cap = 0.22;
                self.staking.ai_continuous_enabled = 1.0;
                self.financing_pm.output_mult = 1.00;
                self.financing_pm.tier_pe_counterbalance = 1.00;
            }
            // out92: continuous staking, static reserve (1.0x), 0.92x Financed PMs
            "out92" => {
                self.staking.rate_elast_min = 1.0;
                self.staking.rate_elast_max = 1.0;
                self.staking.ai_continuous_enabled = 1.0;
                self.financing_pm.output_mult = 0.92;
                self.financing_pm.tier_pe_counterbalance = 1.15;
            }
            // fin15: continuous staking, static reserve (1.0x), +15% Credit INPUT cost (output still 1.00x!)
            "fin15" => {
                self.staking.rate_elast_min = 1.0;
                self.staking.rate_elast_max = 1.0;
                self.staking.ai_continuous_enabled = 1.0;
                self.financing_pm.output_mult = 1.00;
                self.financing_pm.input_mult = 1.15;
                self.financing_pm.tier_pe_counterbalance = 1.00;
            }
            _ => bail!("unknown commit preset: {}", preset),
        }
        Ok(())
    }
}
