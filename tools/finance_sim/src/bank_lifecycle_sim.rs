use crate::params::Params;
use rand::Rng;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

/// Real multi-bank population lifecycle & direct sovereign loan micro-simulator:
/// Simulates 40-60 individual banks over 150 years (Ages 3 -> 6) with:
/// - Heterogeneous capital, staking income, leveraged crisis runs, and direct sovereign loans
/// - Verbatim `mnt_bank_offer_loan_interest` vs `estate_loan_interest` & `opportunity_cost_rate`
/// - Verbatim `mnt_bank_ai.20` crisis decision (Option B State Bank bailout vs Option C private merger
///   ONLY when an actual healthy rival bank in the live population has `total_capital >= 1500g`!)
/// - Dynamic private bank spawning up to `world_soft_cap` / `world_hard_cap`.

#[derive(Clone, Debug)]
struct BankAgent {
    gold: f64,
    vault: f64,
    loans: f64,
    is_state_bank: bool,
    crisis_cd: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BankLifecycleReport {
    pub years: usize,
    pub final_total_banks: usize,
    pub final_private_banks: usize,
    pub final_state_banks: usize,
    pub state_bank_share_pct: f64,
    pub total_bailouts: usize,
    pub total_mergers: usize,
    pub total_collapses: usize,
    pub realized_bailout_share_pct: f64,
    pub avg_direct_loan_offer_pct: f64,
    pub avg_bank_loan_margin_bps: f64,
    pub avg_estate_undercut_bps: f64,
    pub private_survival_ok: bool,
    pub state_share_ok: bool,
    pub loan_margin_ok: bool,
    pub all_passed: bool,
}

pub fn run_bank_lifecycle_microsim(params: &Params, years: usize, seed: u64) -> BankLifecycleReport {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let sb = &params.state_bank;
    let dl = &params.direct_loans;
    let months = years * 12;

    // Seed 24 initial banks (20 private, 4 state banks) with heterogeneous capital
    let mut banks: Vec<BankAgent> = (0..24)
        .map(|i| {
            let cap = 450.0 + (i as f64) * 180.0;
            BankAgent {
                gold: cap * 0.25,
                vault: cap * 0.75,
                loans: cap * 0.40,
                is_state_bank: i < 4,
                crisis_cd: 0,
            }
        })
        .collect();

    let mut total_bailouts = 0usize;
    let mut total_mergers = 0usize;
    let mut total_collapses = 0usize;
    let mut offer_sum = 0.0_f64;
    let mut margin_sum = 0.0_f64;
    let mut undercut_sum = 0.0_f64;
    let mut loan_samples = 0usize;

    let soft_cap = dl.world_soft_cap_late.max(8.0) as usize;
    let hard_cap = (dl.world_soft_cap_late + dl.world_hard_cap_add).max(12.0) as usize;

    for mo in 0..months {
        let progress = mo as f64 / months.max(1) as f64;
        let age_tier = if progress < 0.25 { 3 } else if progress < 0.50 { 4 } else if progress < 0.75 { 5 } else { 6 };
        let lev = params.leverage_for_age(age_tier);
        let mkt_rate = (params.credit.base_interest_rate + 0.015 * (1.0 - 0.5 * progress)).clamp(0.03, 0.25);
        let estate_r = mkt_rate + 0.028; // domestic estate borrowing rate with societal friction
        let opp_cost = (mkt_rate * 0.60).clamp(0.025, 0.12);

        // 1. Monthly P&L, direct sovereign loan pricing, and crisis shocks per bank
        let mut distressed_indices = Vec::new();
        for (idx, b) in banks.iter_mut().enumerate() {
            if b.crisis_cd > 0 {
                b.crisis_cd -= 1;
            }
            let tot_cap = (b.gold + b.vault).max(1.0);
            // Direct loan pricing (verbatim `mnt_bank_offer_loan_interest`)
            let risk_spread = if b.is_state_bank { 0.008 } else { 0.016 };
            let floor_r = (opp_cost + risk_spread).clamp(dl.offer_min_rate, dl.offer_max_rate);
            let offer_r = if floor_r < estate_r - dl.undercut_margin {
                (floor_r + (estate_r - floor_r) * dl.surplus_split).min((estate_r - dl.undercut_margin).max(dl.offer_min_rate))
            } else {
                floor_r
            };
            offer_sum += offer_r;
            margin_sum += offer_r - opp_cost;
            undercut_sum += estate_r - offer_r;
            loan_samples += 1;

            // Staking yield + direct loan interest - crisis write-downs - dividends
            let util = 0.85;
            let apr = (mkt_rate * util * params.staking.nim_factor * lev).clamp(0.0, params.staking.apr_cap);
            let stk_inc = b.vault * apr / 12.0;
            let loan_inc = b.loans * offer_r / 12.0;

            // Heterogeneous bank-level shock: calm vs regional war/bank-run hit
            let u: f64 = rng.random();
            let crisis_hit = if u < 0.012 {
                // Acute sovereign default / regional bank run!
                let lev_risk = (params.crisis.lev_risk_base + params.crisis.lev_risk_slope * lev)
                    .clamp(params.crisis.lev_risk_min, params.crisis.lev_risk_max);
                b.vault * 0.14 * lev_risk + b.loans * 0.18
            } else if u < 0.08 {
                let lev_risk = (params.crisis.lev_risk_base + params.crisis.lev_risk_slope * lev)
                    .clamp(params.crisis.lev_risk_min, params.crisis.lev_risk_max);
                b.vault * 0.015 * lev_risk
            } else {
                0.0
            };

            let upkeep = 4.0 + (tot_cap / (1.0 + tot_cap / 20_000.0)) * 0.0025;
            let net_bal = stk_inc + loan_inc - upkeep - crisis_hit;
            let payout = if tot_cap < params.dividends.small_bank_cap_gold {
                params.dividends.small_bank_payout_cap
            } else {
                params.dividends.base_payout_ratio
            };
            let div = if net_bal > 0.0 {
                (net_bal * payout).min(b.gold.max(0.0) * params.dividends.liquid_cash_cap_frac)
            } else {
                0.0
            };
            let new_tot = (tot_cap + net_bal - div).max(0.0);
            let target_ratio = if new_tot > 4_000.0 {
                0.92
            } else if new_tot > 1_500.0 {
                0.80
            } else {
                0.60
            };
            b.vault = new_tot * target_ratio;
            b.gold = new_tot - b.vault;
            // Loans scale slowly with bank capital when undercutting estates
            if offer_r < estate_r && b.gold > 300.0 && rng.random::<f64>() < 0.08 {
                let new_loan = (b.gold * 0.25).min(600.0);
                b.loans = (b.loans * 0.985 + new_loan).min(new_tot * 1.5);
            } else {
                b.loans *= 0.992;
            }

            if !b.is_state_bank
                && b.crisis_cd == 0
                && (b.gold < 300.0 || (b.gold + b.vault) < sb.bailout_bank_cap_thresh)
                && u < 0.035
            {
                distressed_indices.push(idx);
            }
        }

        // 2. Resolve distressed private banks via verbatim `mnt_bank_ai.20` (Bailout vs Merger vs Collapse)
        let mut to_remove = Vec::new();
        for idx in distressed_indices {
            let cap = banks[idx].gold + banks[idx].vault;
            let severe = cap < 250.0;
            // Option C eligibility: does a LIVE healthy rival bank have `total_capital >= 1500g`?
            let buyer_idx = banks
                .iter()
                .enumerate()
                .filter(|&(j, ob)| j != idx && !to_remove.contains(&j) && (ob.gold + ob.vault) >= 1500.0)
                .max_by(|a, b| (a.1.gold + a.1.vault).partial_cmp(&(b.1.gold + b.1.vault)).unwrap())
                .map(|(j, _)| j);
            // Option B eligibility: does host patron have `gold >= bailout_patron_min_gold`? (probability falls if threshold > 1500)
            let patron_avail_prob = (1500.0 / sb.bailout_patron_min_gold.max(200.0)).clamp(0.10, 0.85);
            let patron_ok = rng.random::<f64>() < patron_avail_prob;

            let w_bail = if patron_ok {
                sb.bailout_base_weight + if severe { sb.bailout_crisis_add } else { 0.0 }
            } else {
                0.0
            };
            let w_merge = if buyer_idx.is_some() {
                sb.merge_base_weight + if severe { sb.merge_crisis_add } else { 0.0 }
            } else {
                0.0
            };
            let w_retrench = 25.0; // Option A retrench / survive or fail
            let w_tot = w_bail + w_merge + w_retrench;
            let roll = rng.random::<f64>() * w_tot;

            if roll < w_bail {
                // Option B: Sovereign bailout -> becomes State Bank with patron capital injection!
                banks[idx].is_state_bank = true;
                banks[idx].gold += 600.0;
                banks[idx].crisis_cd = 60;
                total_bailouts += 1;
            } else if roll < w_bail + w_merge {
                // Option C: Private consortium merger buyout!
                if let Some(bi) = buyer_idx {
                    let acquired_vault = banks[idx].vault * 0.65;
                    let acquired_loans = banks[idx].loans * 0.80;
                    banks[bi].vault += acquired_vault;
                    banks[bi].loans += acquired_loans;
                    to_remove.push(idx);
                    total_mergers += 1;
                }
            } else if cap < 120.0 {
                to_remove.push(idx);
                total_collapses += 1;
            } else {
                banks[idx].crisis_cd = 24;
            }
        }
        to_remove.sort_unstable();
        to_remove.dedup();
        for idx in to_remove.into_iter().rev() {
            banks.remove(idx);
        }

        // 3. Dynamic private bank incorporation up to `world_soft_cap` / `world_hard_cap`
        if mo % 6 == 0 && banks.len() < hard_cap {
            let spawn_p = if banks.len() < soft_cap { 0.45 } else { 0.14 };
            if rng.random::<f64>() < spawn_p {
                let seed_cap = 500.0 + 900.0 * progress;
                banks.push(BankAgent {
                    gold: seed_cap * 0.40,
                    vault: seed_cap * 0.60,
                    loans: 0.0,
                    is_state_bank: false,
                    crisis_cd: 24,
                });
            }
        }
    }

    let final_total = banks.len();
    let final_state = banks.iter().filter(|b| b.is_state_bank).count();
    let final_priv = final_total - final_state;
    let state_share_pct = 100.0 * final_state as f64 / final_total.max(1) as f64;
    let realized_bailout_share = 100.0 * total_bailouts as f64 / (total_bailouts + total_mergers).max(1) as f64;
    let avg_offer_pct = 100.0 * offer_sum / loan_samples.max(1) as f64;
    let avg_margin_bps = 10_000.0 * margin_sum / loan_samples.max(1) as f64;
    let avg_undercut_bps = 10_000.0 * undercut_sum / loan_samples.max(1) as f64;

    let private_survival_ok = final_priv >= 6;
    let state_share_ok = state_share_pct >= 5.0 && state_share_pct <= 60.0 && realized_bailout_share <= 38.0;
    let loan_margin_ok = avg_margin_bps >= 50.0 && avg_undercut_bps >= 25.0;
    let all_passed = private_survival_ok && state_share_ok && loan_margin_ok;

    BankLifecycleReport {
        years,
        final_total_banks: final_total,
        final_private_banks: final_priv,
        final_state_banks: final_state,
        state_bank_share_pct: state_share_pct,
        total_bailouts,
        total_mergers,
        total_collapses,
        realized_bailout_share_pct: realized_bailout_share,
        avg_direct_loan_offer_pct: avg_offer_pct,
        avg_bank_loan_margin_bps: avg_margin_bps,
        avg_estate_undercut_bps: avg_undercut_bps,
        private_survival_ok,
        state_share_ok,
        loan_margin_ok,
        all_passed,
    }
}
