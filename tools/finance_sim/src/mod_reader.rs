use crate::params::Params;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExtractedConstant {
    pub key: String,
    pub value: f64,
    pub source_file: String,
    pub line: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModExtractionReport {
    pub mod_root: String,
    pub extracted: Vec<ExtractedConstant>,
    pub warnings: Vec<String>,
    pub financing_pm_count: usize,
    pub financing_pm_avg_output: f64,
}

/// Extract a floating-point literal following `needle` within a bounded window after `anchor` in `text`.
fn extract_after(text: &str, anchor: &str, needle: &str, max_window: usize) -> Option<(f64, usize)> {
    let a_pos = text.find(anchor)?;
    let win_end = (a_pos + max_window).min(text.len());
    let win = &text[a_pos..win_end];
    let n_pos = win.find(needle)?;
    let rest = win[n_pos + needle.len()..].trim_start();
    let mut end = 0usize;
    for (idx, ch) in rest.char_indices() {
        if ch.is_ascii_digit() || ch == '-' || ch == '.' || ch == '+' {
            end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    let val = rest[..end].parse::<f64>().ok()?;
    let abs_pos = a_pos + n_pos;
    let line = text[..abs_pos].bytes().filter(|&b| b == b'\n').count() + 1;
    Some((val, line))
}

fn record_const(
    p: &mut Params,
    extracted: &mut Vec<ExtractedConstant>,
    warnings: &mut Vec<String>,
    key: &str,
    src: &str,
    res: Option<(f64, usize)>,
) {
    if let Some((val, line)) = res {
        if p.set_key(key, val).is_ok() {
            extracted.push(ExtractedConstant {
                key: key.to_string(),
                value: val,
                source_file: src.to_string(),
                line,
            });
        }
    } else {
        warnings.push(format!("Could not extract {} from {} (using default)", key, src));
    }
}

/// Scan any file for `# @sim: <key>` inline tags (sweet-spot refactor-proof tagging!).
/// Example: `max = 0.14 # @sim: staking.apr_cap`
fn scan_sim_tags(
    txt: &str,
    src: &str,
    p: &mut Params,
    extracted: &mut Vec<ExtractedConstant>,
    tagged_keys: &mut std::collections::HashSet<String>,
) {
    for (idx, line) in txt.lines().enumerate() {
        if let Some(pos) = line.find("# @sim:") {
            let key = line[pos + 7..].split_whitespace().next().unwrap_or("").trim();
            if key.is_empty() {
                continue;
            }
            let code = &line[..pos];
            // Extract the last numeric token before `# @sim:`
            let num = code
                .split(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
                .rev()
                .find_map(|tok| tok.parse::<f64>().ok());
            if let Some(val) = num {
                if p.set_key(key, val).is_ok() {
                    tagged_keys.insert(key.to_string());
                    extracted.push(ExtractedConstant {
                        key: key.to_string(),
                        value: val,
                        source_file: format!("{} (@sim)", src),
                        line: idx + 1,
                    });
                }
            }
        }
    }
}

/// Parse live numeric constants directly from the MnT-EU5 mod `.txt` files (`--mod-root <repo>`).
/// Priority: (1) inline `# @sim: <key>` tags, (2) exact script anchors across all finance files.
/// Requires ZERO `.eu5` save files and ZERO EU5 binary — designed directly for GitHub Actions CI/CD!
pub fn load_params_from_mod(mod_root: &Path, defaults: &Params) -> Result<(Params, ModExtractionReport)> {
    let mut p = defaults.clone();
    let mut extracted = Vec::new();
    let mut warnings = Vec::new();
    let mut tagged_keys = std::collections::HashSet::<String>::new();
    macro_rules! rec {
        ($key:expr, $src:expr, $res:expr) => {
            if !tagged_keys.contains($key) {
                record_const(&mut p, &mut extracted, &mut warnings, $key, $src, $res);
            }
        };
    }

    // --- 0. If Stage-2 unified `MnT_finance_params.txt` exists, read its `mnt_fin_cfg_*` constants first ---
    let unified_path = mod_root.join("in_game/common/script_values/MnT_finance_params.txt");
    if unified_path.exists() {
        let txt = std::fs::read_to_string(&unified_path)?;
        for (idx, raw_line) in txt.lines().enumerate() {
            let line = raw_line.trim();
            if let Some(rest) = line.strip_prefix("mnt_fin_cfg_") {
                if let Some((name, rhs)) = rest.split_once('=') {
                    let key = name.trim().replace("__", ".");
                    let rhs_clean = rhs.split('#').next().unwrap_or("").trim();
                    if let Ok(val) = rhs_clean.parse::<f64>() {
                        rec!(&key, "MnT_finance_params.txt", Some((val, idx + 1)));
                    }
                }
            }
        }
    }

    // --- 1. in_game/common/script_values/MnT_credit.txt ---
    let credit_path = mod_root.join("in_game/common/script_values/MnT_credit.txt");
    if credit_path.exists() {
        let txt = std::fs::read_to_string(&credit_path)
            .with_context(|| format!("reading {}", credit_path.display()))?;
        let src = "in_game/common/script_values/MnT_credit.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("credit.depth_half_supply", src, extract_after(&txt, "mnt_credit_market_depth_factor = {", "add = ", 400));
        rec!("credit.quote_buffer", src, extract_after(&txt, "mnt_credit_lending_quote = {", "add = ", 200));
        rec!("credit.deficit_rate_denom_add", src, extract_after(&txt, "mnt_credit_market_interest_adjustment = {", "add = ", 350));
        rec!("credit.deficit_rate_max_add", src, extract_after(&txt, "mnt_credit_market_interest_adjustment = {", "multiply = ", 350));
        rec!("credit.surplus_rate_slope", src, extract_after(&txt, "name = mnt_mkt_depth", "multiply = ", 500));
        rec!("credit.surplus_rate_min_adj", src, extract_after(&txt, "name = mnt_mkt_depth", "min = -", 550).map(|(v, l)| (-v, l)));
    } else {
        warnings.push(format!("Missing {}", credit_path.display()));
    }

    // --- 2. in_game/common/scripted_effects/MnT_credit_bank_ai.txt ---
    let bank_path = mod_root.join("in_game/common/scripted_effects/MnT_credit_bank_ai.txt");
    if bank_path.exists() {
        let txt = std::fs::read_to_string(&bank_path)
            .with_context(|| format!("reading {}", bank_path.display()))?;
        let src = "in_game/common/scripted_effects/MnT_credit_bank_ai.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("staking.denom_vref_slope", src, extract_after(&txt, "name = mnt_bank_stake_world_val_scale", "multiply = ", 260));
        rec!("staking.denom_base", src, extract_after(&txt, "name = mnt_bank_stake_world_val_scale", "add = ", 280));
        rec!("staking.rate_elast_ref", src, extract_after(&txt, "name = mnt_stk_m_relast", "divide = ", 200));
        rec!("staking.rate_elast_min", src, extract_after(&txt, "name = mnt_stk_m_relast", "min = ", 220));
        rec!("staking.rate_elast_max", src, extract_after(&txt, "name = mnt_stk_m_relast", "max = ", 240));
        rec!("staking.nim_factor", src, {
            let a = txt.find("name = mnt_stk_bm_apr");
            a.and_then(|pos| {
                let w = &txt[pos..(pos + 320).min(txt.len())];
                let base_line = txt[..pos].bytes().filter(|&b| b == b'\n').count() + 1;
                for (i, ln) in w.lines().enumerate() {
                    if let Some(rhs) = ln.trim().strip_prefix("multiply = ") {
                        if let Ok(v) = rhs.trim().parse::<f64>() {
                            return Some((v, base_line + i));
                        }
                    }
                }
                None
            })
        });
        rec!("staking.apr_cap", src, extract_after(&txt, "name = mnt_stk_bm_apr", "max = ", 320));
        // Institutional leverage ladder (exact section anchored at comment)
        if let Some(lev_sec_pos) = txt.find("Institutional Fractional-Reserve Leverage:") {
            let ltxt = &txt[lev_sec_pos..(lev_sec_pos + 3200).min(txt.len())];
            let base_line = txt[..lev_sec_pos].bytes().filter(|&b| b == b'\n').count();
            let adj = |r: Option<(f64, usize)>| r.map(|(v, l)| (v, l + base_line));
            rec!("staking.lev_age6", src, adj(extract_after(ltxt, "clearing_house_advance", "mnt_bank_stake_leverage value = ", 450)));
            rec!("staking.lev_age5", src, adj(extract_after(ltxt, "stock_exchange_advance", "mnt_bank_stake_leverage value = ", 450)));
            rec!("staking.lev_age4", src, adj(extract_after(ltxt, "global_trade_advance", "mnt_bank_stake_leverage value = ", 450)));
            rec!("staking.lev_age3", src, adj(extract_after(ltxt, "basic_financial_instruments", "mnt_bank_stake_leverage value = ", 450)));
            rec!("staking.lev_age2", src, adj(extract_after(ltxt, "banking_advance", "mnt_bank_stake_leverage value = ", 450)));
        }
        rec!("staking.eff_lev_max", src, extract_after(&txt, "name = mnt_stk_b_eff_lev", "min = 0.35\n\t\t\t\t\t\tmax = ", 320));
        rec!("staking.ai_ratio_max_calm", src, extract_after(&txt, "var:mnt_bank_stake_calm_months >= 12", "mnt_stk_max_cap value = ", 160));
        rec!("staking.ai_liq_buf_neutral", src, extract_after(&txt, "name = mnt_stk_liq_buf", "value = ", 60));
        rec!("staking.ai_util_threshold", src, extract_after(&txt, "name = mnt_stk_util_cap", "divide = ", 200));
        rec!("staking.ai_apr_per_lev_threshold", src, extract_after(&txt, "name = mnt_stk_apr_cap", "divide = ", 200));
        rec!("credit.neg_demand_cap_frac", src, extract_after(&txt, "name = mnt_stk_m_neg_dem", "multiply = ", 240));
        rec!("credit.stockpile_taper_slope", src, extract_after(&txt, "name = mnt_stk_m_inject", "multiply = ", 240));
        rec!("credit.base_interest_rate", src, extract_after(&txt, "max = 0.40", "add = ", 60));
        rec!("crisis.lev_risk_slope", src, extract_after(&txt, "name = mnt_stk_lev_risk", "multiply = ", 200));
        rec!("crisis.lev_risk_base", src, extract_after(&txt, "name = mnt_stk_lev_risk", "add = ", 220));
        rec!("crisis.lev_risk_min", src, extract_after(&txt, "name = mnt_stk_lev_risk", "min = ", 240));
        rec!("crisis.lev_risk_max", src, extract_after(&txt, "name = mnt_stk_lev_risk", "max = ", 260));
        rec!("crisis.ongoing_rate_cap", src, extract_after(&txt, "name = mnt_stk_r_ongoing", "max = ", 420));
        rec!("crisis.subprime_util_thresh", src, extract_after(&txt, "name = mnt_stk_rfy_u", "value = {\n\t\t\t\t\tvalue = ", 160));
        rec!("crisis.subprime_rate_thresh", src, extract_after(&txt, "name = mnt_stk_rfy_r", "value = {\n\t\t\t\t\tvalue = ", 160));
        rec!("crisis.subprime_max_rate", src, extract_after(&txt, "name = mnt_stk_r_subprime\n\t\t\t\tvalue = {", "max = ", 260));
        rec!("crisis.alloc_risk_penalty_mult", src, extract_after(&txt, "name = mnt_stk_m_rpen", "multiply = ", 220));
        p.staking.ai_continuous_enabled = if txt.contains("mnt_stk_liq_ratio") { 1.0 } else { 0.0 };
        if !txt.contains("mnt_stk_rate_mult") && !tagged_keys.contains("staking.rate_elast_min") {
            p.staking.rate_elast_min = 1.0;
            p.staking.rate_elast_max = 1.0;
        }
    } else {
        warnings.push(format!("Missing {}", bank_path.display()));
    }

    // --- 3. in_game/common/scripted_effects/MnT_stock_market_effects.txt ---
    let stock_path = mod_root.join("in_game/common/scripted_effects/MnT_stock_market_effects.txt");
    if stock_path.exists() {
        let txt = std::fs::read_to_string(&stock_path)
            .with_context(|| format!("reading {}", stock_path.display()))?;
        let src = "in_game/common/scripted_effects/MnT_stock_market_effects.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("bourse.income_ema_alpha", src, extract_after(&txt, "name = mnt_stock_smoothed_income", "local_var:mnt_stock_net_profit\n\t\t\t\t\tmultiply = ", 350));
        rec!("bourse.rf_base", src, extract_after(&txt, "name = mnt_stock_rf", "value = {\n\t\t\tvalue = ", 120));
        rec!("bourse.rf_anchor_credit_price", src, extract_after(&txt, "name = mnt_stock_rf", "mnt_stock_credit_price < ", 240));
        rec!("bourse.equity_risk_premium", src, extract_after(&txt, "name = mnt_stock_r\n", "add = ", 180));
        rec!("bourse.min_rg_spread", src, extract_after(&txt, "name = mnt_stock_rg_spread", "min = ", 200));
        rec!("bourse.pe_min", src, extract_after(&txt, "name = mnt_stock_pe", "min = ", 240));
        rec!("bourse.pe_max", src, extract_after(&txt, "name = mnt_stock_pe", "max = ", 260));
        rec!("bourse.net_liq_cash_w", src, extract_after(&txt, "name = mnt_stock_net_liq", "multiply = ", 180));
        rec!("bourse.net_liq_vault_w", src, extract_after(&txt, "name = mnt_stock_net_liq", "mnt_stock_staked_vault multiply = ", 300));
        rec!("bourse.ev_netliq_add_w", src, extract_after(&txt, "name = mnt_stock_intrinsic_ps", "multiply = ", 220));
        rec!("bourse.ev_netliq_floor_w", src, extract_after(&txt, "name = mnt_stock_intrinsic_ps", "min = { value = local_var:mnt_stock_net_liq_ps multiply = ", 320));
        rec!("bourse.sentiment_reversion", src, extract_after(&txt, "name = mnt_stock_new_sentiment", "add = ", 220));
        rec!("bourse.sentiment_damping", src, extract_after(&txt, "name = mnt_stock_eff_sent", "multiply = ", 220));
        rec!("dividends.base_payout_ratio", src, extract_after(&txt, "NOT = { has_variable = mnt_stock_payout_ratio }", "value = ", 160));
        rec!("dividends.small_bank_cap_gold", src, extract_after(&txt, "Small-Bank Dividend Retention Floor", "mnt_bank_total_capital < ", 800));
        rec!("dividends.small_bank_payout_cap", src, extract_after(&txt, "mnt_bank_total_capital < ", "mnt_stock_eff_payout value = ", 220));
        rec!("dividends.special_div_min_cap", src, extract_after(&txt, "mnt_stock_res_months > 60", "mnt_stock_liq_plus_vault > ", 0).or_else(|| {
            let pos = txt.find("local_var:mnt_stock_liq_plus_vault > ")?;
            extract_after(&txt[pos..], "local_var:mnt_stock_liq_plus_vault", "> ", 60).map(|(v, _)| {
                let ln = txt[..pos].bytes().filter(|&b| b == b'\n').count() + 1;
                (v, ln)
            })
        }));
        rec!("dividends.special_div_start_months", src, extract_after(&txt, "local_var:mnt_stock_res_months", "> ", 60));
        rec!("dividends.special_div_ramp_months", src, extract_after(&txt, "name = mnt_stock_spec_rate\n", "divide = ", 220));
        rec!("dividends.liquid_cash_cap_frac", src, extract_after(&txt, "value = local_var:mnt_stock_div_pool", "value = gold multiply = ", 160));
        // Orderbook & bubble-burst microstructure constants
        rec!("orderbook.urgent_ask_min", src, extract_after(&txt, "mnt_stock_compute_personal_ask_price = {", "mnt_stock_price_mult value = ", 300));
        rec!("orderbook.urgent_ask_max", src, extract_after(&txt, "mnt_stock_price_mult value = 0.98", "mnt_stock_price_mult value = ", 160));
        rec!("orderbook.aggressive_bid_min", src, extract_after(&txt, "mnt_stock_compute_personal_bid_price = {", "mnt_stock_price_mult value = ", 300));
        rec!("orderbook.aggressive_bid_max", src, extract_after(&txt, "mnt_stock_price_mult value = 1.075", "mnt_stock_price_mult value = ", 160));
        rec!("orderbook.quiet_fair_drift", src, extract_after(&txt, "value = var:mnt_stock_fair_price", "multiply = ", 120));
        rec!("orderbook.bubble_burst_sent_thresh", src, extract_after(&txt, "mnt_sw_burst_candidate value = 0", "mnt_stock_new_sentiment > ", 320));
        rec!("orderbook.bubble_burst_post_sent", src, extract_after(&txt, "BUBBLE-BURST company=", "mnt_stock_new_sentiment value = ", 500));
        rec!("orderbook.crash_hangover_months", src, extract_after(&txt, "BUBBLE-BURST company=", "mnt_stock_crash_hangover value = ", 650));
        rec!("orderbook.bubble_burst_drop_min", src, extract_after(&txt, "name = mnt_sw_burst_drop", "multiply = ", 260));
        rec!("orderbook.bubble_burst_drop_max", src, extract_after(&txt, "name = mnt_sw_burst_drop", "max = { value = local_var:mnt_sw_burst_pre_price multiply = ", 340));
    } else {
        warnings.push(format!("Missing {}", stock_path.display()));
    }

    // --- 3b. Orderbook brokerage fee (`MnT_stock_market_values.txt`) ---
    let sv_stock_path = mod_root.join("in_game/common/script_values/MnT_stock_market_values.txt");
    if sv_stock_path.exists() {
        let txt = std::fs::read_to_string(&sv_stock_path)?;
        let src = "in_game/common/script_values/MnT_stock_market_values.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("orderbook.brokerage_fee_rate", src, extract_after(&txt, "mnt_stock_brokerage_fee_rate = {", "value = ", 120));
    }

    // --- 3c. Direct sovereign loan pricing & bank caps (`script_values/MnT_credit_bank_ai.txt`) ---
    let sv_bank_path = mod_root.join("in_game/common/script_values/MnT_credit_bank_ai.txt");
    if sv_bank_path.exists() {
        let txt = std::fs::read_to_string(&sv_bank_path)?;
        let src = "in_game/common/script_values/MnT_credit_bank_ai.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("direct_loans.undercut_margin", src, extract_after(&txt, "mnt_bank_offer_loan_interest = {", "subtract = ", 500));
        rec!("direct_loans.surplus_split", src, extract_after(&txt, "mnt_bank_offer_loan_interest = {", "multiply = ", 620));
        rec!("direct_loans.offer_min_rate", src, extract_after(&txt, "mnt_bank_offer_loan_interest = {", "\n\tmin = ", 1200));
        rec!("direct_loans.offer_max_rate", src, extract_after(&txt, "mnt_bank_offer_loan_interest = {", "\n\tmax = ", 1200));
        rec!("direct_loans.refinance_markup", src, extract_after(&txt, "mnt_bank_refinance_min_interest = {", "add = ", 260));
        rec!("direct_loans.refinance_min", src, extract_after(&txt, "mnt_bank_refinance_min_interest = {", "min = ", 320));
        rec!("direct_loans.refinance_max", src, extract_after(&txt, "mnt_bank_refinance_min_interest = {", "max = ", 340));
        rec!("direct_loans.world_soft_cap_late", src, extract_after(&txt, "mnt_bank_world_soft_cap = {", "else = {\n\t\tvalue = ", 320));
        rec!("direct_loans.world_hard_cap_add", src, extract_after(&txt, "mnt_bank_world_hard_cap = {", "add = ", 160));
    }

    // --- 3d. State Bank bailout vs. merger weights (`events/MnT_credit_bank_ai.txt`) ---
    let ev_bank_path = mod_root.join("in_game/events/MnT_credit_bank_ai.txt");
    if ev_bank_path.exists() {
        let txt = std::fs::read_to_string(&ev_bank_path)?;
        let src = "in_game/events/MnT_credit_bank_ai.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("state_bank.bailout_bank_cap_thresh", src, extract_after(&txt, "name = mnt_bank_ai.20.b", "mnt_bank_total_capital < ", 300));
        rec!("state_bank.bailout_patron_min_gold", src, extract_after(&txt, "name = mnt_bank_ai.20.b", "gold >= ", 700));
        rec!("state_bank.bailout_base_weight", src, extract_after(&txt, "name = mnt_bank_ai.20.b", "base = ", 950));
        rec!("state_bank.bailout_crisis_add", src, extract_after(&txt, "name = mnt_bank_ai.20.b", "add = ", 1050));
        rec!("state_bank.merge_base_weight", src, extract_after(&txt, "name = mnt_bank_ai.20.c", "base = ", 950));
        rec!("state_bank.merge_crisis_add", src, extract_after(&txt, "name = mnt_bank_ai.20.c", "add = ", 1050));
    }

    // --- 3e. Charter Diplomacy acceptance & native-offer anti-spam (`MnT_credit_bank_interactions.txt` + `mnt_banking_charter.txt`) ---
    let inter_bank_path = mod_root.join("in_game/common/country_interactions/MnT_credit_bank_interactions.txt");
    if inter_bank_path.exists() {
        let txt = std::fs::read_to_string(&inter_bank_path)?;
        let src = "in_game/common/country_interactions/MnT_credit_bank_interactions.txt";
        scan_sim_tags(&txt, src, &mut p, &mut extracted, &mut tagged_keys);
        rec!("charters.bank_opinion_div", src, extract_after(&txt, "THEIR_OPINION_TOOLTIP", "divide = ", 160));
        rec!("charters.bank_base_reluctance", src, extract_after(&txt, "DIPLOREASON_BASE_RELUCTANCE", "value = ", 100));
        rec!("charters.bank_deficit_bonus", src, extract_after(&txt, "MNT_BANK_MARKET_CREDIT_DEFICIT", "value = ", 100));
        rec!("charters.bank_loan_war_bonus", src, extract_after(&txt, "num_loans > 0", "value = ", 180));
        rec!("charters.bank_charter_cap_count", src, extract_after(&txt, "type = mnt_banking_charter", "count >= ", 100));
    }
    let rel_bank_path = mod_root.join("in_game/common/scripted_relations/mnt_banking_charter.txt");
    if rel_bank_path.exists() {
        let txt = std::fs::read_to_string(&rel_bank_path)?;
        let blocked = if txt.contains("should_ai_offer_trigger = { always = no }")
            || txt.contains("should_ai_offer_trigger = {\n\t\talways = no")
        {
            1.0
        } else {
            0.0
        };
        rec!("charters.native_ai_offer_blocked", "in_game/common/scripted_relations/mnt_banking_charter.txt", Some((blocked, 1)));
    }

    // --- 4. in_game/common/production_methods/MnT_credit_financing.txt ---
    let pm_path = mod_root.join("in_game/common/production_methods/MnT_credit_financing.txt");
    let mut pm_count = 0usize;
    let mut pm_out_sum = 0.0f64;
    if pm_path.exists() {
        let txt = std::fs::read_to_string(&pm_path)
            .with_context(|| format!("reading {}", pm_path.display()))?;
        for ln in txt.lines() {
            let t = ln.trim();
            if let Some(rhs) = t.strip_prefix("output = ") {
                if let Ok(v) = rhs.trim().parse::<f64>() {
                    pm_count += 1;
                    pm_out_sum += v;
                }
            }
        }
        if pm_count > 0 {
            let avg_out = pm_out_sum / pm_count as f64;
            // Base Financed PM input scale is 0.25 -> output_mult = avg_out / 0.25 (0.2125 / 0.25 = 0.85)
            let out_mult = (avg_out / 0.25).clamp(0.40, 1.50);
            rec!(
                "financing_pm.output_mult",
                "in_game/common/production_methods/MnT_credit_financing.txt",
                Some((out_mult, 1))
            );
        }
    } else {
        warnings.push(format!("Missing {}", pm_path.display()));
    }

    Ok((
        p,
        ModExtractionReport {
            mod_root: mod_root.display().to_string(),
            extracted,
            warnings,
            financing_pm_count: pm_count,
            financing_pm_avg_output: if pm_count > 0 { pm_out_sum / pm_count as f64 } else { 0.0 },
        },
    ))
}
