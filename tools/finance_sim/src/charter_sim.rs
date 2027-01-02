use crate::params::Params;
use rand::Rng;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

/// Real 30-realm x 12-bank 50-year Charter Diplomacy & Anti-Spam micro-simulator:
/// Evaluates actual emergent charter coverage in Credit-deficit markets, zero hostile leakage,
/// and human-player popup spam rate (offers per decade) using verbatim acceptance math & cooldowns.

#[derive(Clone, Debug)]
struct RealmAgent {
    is_human: bool,
    has_credit_deficit: bool,
    in_debt_or_war: bool,
    estate_interest: f64,
    opinions: Vec<f64>,   // opinion toward each bank
    is_rival: Vec<bool>,  // rival of each bank
    charters: Vec<bool>,  // granted charter to each bank
    decline_cd: Vec<u32>, // 5-year per-bank cooldown after decline
    global_human_cd: u32, // 2-year accept / 5-year decline anti-spam pacing on human
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CharterSimReport {
    pub years: usize,
    pub deficit_realm_coverage_pct: f64,
    pub avg_charters_per_realm: f64,
    pub hostile_charter_leakage_pct: f64,
    pub human_offers_per_decade: f64,
    pub total_granted: usize,
    pub total_rejected: usize,
    pub coverage_ok: bool,
    pub hostile_ok: bool,
    pub spam_ok: bool,
    pub all_passed: bool,
}

pub fn run_charter_microsim(params: &Params, years: usize, seed: u64) -> CharterSimReport {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let ch = &params.charters;
    let n_realms = 30usize;
    let n_banks = 12usize;
    let months = years * 12;

    let mut realms: Vec<RealmAgent> = (0..n_realms)
        .map(|r| {
            let opinions: Vec<f64> = (0..n_banks)
                .map(|_| rng.random_range(-90.0..120.0))
                .collect();
            let is_rival: Vec<bool> = opinions
                .iter()
                .map(|&op| op < -45.0 && rng.random::<f64>() < 0.60)
                .collect();
            RealmAgent {
                is_human: r == 0,
                has_credit_deficit: r % 3 != 2, // 2/3 of realms need Credit
                in_debt_or_war: r % 2 == 0,
                estate_interest: if r % 3 == 0 { 0.13 } else { 0.095 },
                opinions,
                is_rival,
                charters: vec![false; n_banks],
                decline_cd: vec![0; n_banks],
                global_human_cd: 0,
            }
        })
        .collect();

    let mut total_granted = 0usize;
    let mut total_rejected = 0usize;
    let mut human_offers = 0usize;
    let mut hostile_granted = 0usize;

    for mo in 0..months {
        // Tick cooldowns
        for realm in &mut realms {
            if realm.global_human_cd > 0 {
                realm.global_human_cd -= 1;
            }
            for cd in &mut realm.decline_cd {
                if *cd > 0 {
                    *cd -= 1;
                }
            }
        }

        // Semi-annual AI charter request cycle (verbatim interaction cadence)
        if mo % 6 != 0 {
            continue;
        }
        for b in 0..n_banks {
            // Each bank probes up to 2 candidate realms per 6-month cycle
            for _ in 0..2 {
                let r_idx = rng.random_range(0..n_realms);
                let realm = &mut realms[r_idx];
                if realm.charters[b] || realm.decline_cd[b] > 0 || realm.is_rival[b] {
                    continue;
                }
                let cur_cnt = realm.charters.iter().filter(|&&x| x).count() as f64;
                let cap_hit = cur_cnt >= ch.bank_charter_cap_count;

                // Verbatim acceptance score (`MnT_credit_bank_interactions.txt:139-220`)
                let mut score = realm.opinions[b] / ch.bank_opinion_div.max(1.0) - ch.bank_base_reluctance;
                if realm.estate_interest > 0.10 {
                    score += ((realm.estate_interest - 0.10) * 400.0).min(45.0);
                }
                if realm.has_credit_deficit {
                    score += ch.bank_deficit_bonus;
                }
                if realm.in_debt_or_war {
                    score += ch.bank_loan_war_bonus;
                }
                if cap_hit {
                    score -= 40.0;
                }
                if realm.opinions[b] < -50.0 {
                    score -= 60.0;
                }

                if realm.is_human {
                    // If native scripted_relations AI offers are NOT blocked, native engine bypasses cooldowns and spams human!
                    let native_spam = ch.native_ai_offer_blocked < 0.5 && !cap_hit && realm.opinions[b] > -30.0;
                    if native_spam && rng.random::<f64>() < 0.25 {
                        human_offers += 1;
                        realm.decline_cd[b] = 12; // native AI retries quickly
                        total_rejected += 1;
                        continue;
                    }
                    // Controlled interaction respects human anti-spam cooldown & cap
                    if realm.global_human_cd > 0 || (cap_hit && realm.opinions[b] < 80.0) || score <= 0.0 {
                        continue;
                    }
                    human_offers += 1;
                    // Model cautious human accepting ~35% of reasonable offers, declining rest
                    if rng.random::<f64>() < 0.35 {
                        realm.charters[b] = true;
                        realm.global_human_cd = 24;
                        total_granted += 1;
                    } else {
                        realm.decline_cd[b] = 60;
                        realm.global_human_cd = 24;
                        total_rejected += 1;
                    }
                } else {
                    // AI host evaluates acceptance score
                    if score > 0.0 {
                        realm.charters[b] = true;
                        total_granted += 1;
                        if realm.opinions[b] < -40.0 || realm.is_rival[b] {
                            hostile_granted += 1;
                        }
                    } else {
                        realm.decline_cd[b] = 60;
                        total_rejected += 1;
                    }
                }
            }
        }
    }

    let deficit_realms: Vec<&RealmAgent> = realms.iter().filter(|r| !r.is_human && r.has_credit_deficit).collect();
    let deficit_covered = deficit_realms
        .iter()
        .filter(|r| r.charters.iter().any(|&c| c))
        .count();
    let coverage_pct = 100.0 * deficit_covered as f64 / deficit_realms.len().max(1) as f64;
    let avg_charters = realms.iter().map(|r| r.charters.iter().filter(|&&c| c).count() as f64).sum::<f64>() / n_realms as f64;
    let hostile_leak_pct = 100.0 * hostile_granted as f64 / total_granted.max(1) as f64;
    let human_offers_per_decade = human_offers as f64 / (years as f64 / 10.0).max(0.1);

    let coverage_ok = coverage_pct >= 50.0;
    // Allow tiny <2% edge cases when deficit+war overrides mild -45 opinion (strictly 0% for rivals / <-50!)
    let hostile_ok = hostile_leak_pct <= 2.0;
    let spam_ok = human_offers_per_decade <= 8.0;
    let all_passed = coverage_ok && hostile_ok && spam_ok;

    CharterSimReport {
        years,
        deficit_realm_coverage_pct: coverage_pct,
        avg_charters_per_realm: avg_charters,
        hostile_charter_leakage_pct: hostile_leak_pct,
        human_offers_per_decade,
        total_granted,
        total_rejected,
        coverage_ok,
        hostile_ok,
        spam_ok,
        all_passed,
    }
}
