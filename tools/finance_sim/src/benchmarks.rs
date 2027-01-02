use crate::model::{BankDriver, MacroEnv, MarketDriver, SimState};
use crate::params::Params;

/// Built-in canonical 6-Age macro benchmarks (1362 -> 1775) anchored once from MnT-EU5 longrun telemetry.
/// Requires ZERO `.eu5` save files — embedded directly in the Rust binary for GitHub Actions CI/CD!
#[derive(Clone, Debug)]
pub struct AgeBenchmarkSpec {
    pub age: u8,
    pub name: &'static str,
    pub year: f64,
    pub world_vref: f64,
    pub n_markets: f64,
    pub n_staked_markets: f64,
    pub native_supply_total: f64,
    pub potential_pm_demand_total: f64,
    pub other_demand_total: f64,
    pub avg_pe: f64,
    pub n_banks: f64,
    pub total_bank_cap: f64,
    pub top1_bank_cap: f64,
    pub total_loans: f64,
    pub corp_mcap_total: f64,
    /// Healthy CI corridors for this Age:
    pub credit_imp_min_pct: f64,
    pub credit_imp_max_pct: f64,
    pub max_bank_bourse_share_pct: f64,
}

pub const CANONICAL_AGES: &[AgeBenchmarkSpec] = &[
    AgeBenchmarkSpec {
        age: 1,
        name: "Age 1 (Traditions, 1362)",
        year: 1362.0,
        world_vref: 683.0,
        n_markets: 108.0,
        n_staked_markets: 4.0,
        native_supply_total: 24.0,
        potential_pm_demand_total: 8.0,
        other_demand_total: 26.0,
        avg_pe: 1.00,
        n_banks: 5.0,
        total_bank_cap: 1_500.0,
        top1_bank_cap: 500.0,
        total_loans: 600.0,
        corp_mcap_total: 5_000.0,
        credit_imp_min_pct: -20.0,
        credit_imp_max_pct: 65.0,
        max_bank_bourse_share_pct: 65.0,
    },
    AgeBenchmarkSpec {
        age: 2,
        name: "Age 2 (Renaissance, 1450)",
        year: 1450.0,
        world_vref: 1004.0,
        n_markets: 108.0,
        n_staked_markets: 20.0,
        native_supply_total: 55.0,
        potential_pm_demand_total: 120.0,
        other_demand_total: 25.0,
        avg_pe: 1.08,
        n_banks: 35.0,
        total_bank_cap: 12_800.0,
        top1_bank_cap: 1_800.0,
        total_loans: 14_800.0,
        corp_mcap_total: 40_000.0,
        credit_imp_min_pct: -15.0,
        credit_imp_max_pct: 60.0,
        max_bank_bourse_share_pct: 55.0,
    },
    AgeBenchmarkSpec {
        age: 3,
        name: "Age 3 (Discovery, 1550)",
        year: 1550.0,
        world_vref: 1758.0,
        n_markets: 113.0,
        n_staked_markets: 32.0,
        native_supply_total: 155.0,
        potential_pm_demand_total: 360.0,
        other_demand_total: 35.0,
        avg_pe: 1.22,
        n_banks: 55.0,
        total_bank_cap: 22_000.0,
        top1_bank_cap: 2_500.0,
        total_loans: 20_000.0,
        corp_mcap_total: 250_000.0,
        credit_imp_min_pct: -10.0,
        credit_imp_max_pct: 55.0,
        max_bank_bourse_share_pct: 40.0,
    },
    AgeBenchmarkSpec {
        age: 4,
        name: "Age 4 (Reformation, 1650)",
        year: 1650.0,
        world_vref: 2874.0,
        n_markets: 120.0,
        n_staked_markets: 30.0,
        native_supply_total: 365.0,
        potential_pm_demand_total: 640.0,
        other_demand_total: 75.0,
        avg_pe: 1.38,
        n_banks: 55.0,
        total_bank_cap: 38_000.0,
        top1_bank_cap: 6_500.0,
        total_loans: 35_000.0,
        corp_mcap_total: 1_050_000.0,
        credit_imp_min_pct: -10.0,
        credit_imp_max_pct: 40.0,
        max_bank_bourse_share_pct: 30.0,
    },
    AgeBenchmarkSpec {
        age: 5,
        name: "Age 5 (Absolutism, 1715)",
        year: 1715.0,
        world_vref: 3755.0,
        n_markets: 122.0,
        n_staked_markets: 36.0,
        native_supply_total: 590.0,
        potential_pm_demand_total: 1_050.0,
        other_demand_total: 195.0,
        avg_pe: 1.52,
        n_banks: 62.0,
        total_bank_cap: 205_000.0,
        top1_bank_cap: 63_000.0,
        total_loans: 80_000.0,
        corp_mcap_total: 3_000_000.0,
        credit_imp_min_pct: -15.0,
        credit_imp_max_pct: 32.0,
        max_bank_bourse_share_pct: 25.0,
    },
    AgeBenchmarkSpec {
        age: 6,
        name: "Age 6 (Revolutions, 1775)",
        year: 1775.0,
        world_vref: 4623.0,
        n_markets: 125.0,
        n_staked_markets: 35.0,
        native_supply_total: 820.0,
        potential_pm_demand_total: 1_450.0,
        other_demand_total: 270.0,
        avg_pe: 1.68,
        n_banks: 60.0,
        total_bank_cap: 250_000.0,
        top1_bank_cap: 105_000.0,
        total_loans: 165_000.0,
        corp_mcap_total: 4_900_000.0,
        credit_imp_min_pct: -15.0,
        credit_imp_max_pct: 30.0,
        max_bank_bourse_share_pct: 25.0,
    },
];

/// Build the 5-archetype `(MacroEnv, SimState<f64>)` purely from a canonical Age spec (ZERO `.eu5` save files!).
pub fn build_benchmark_age(spec: &AgeBenchmarkSpec, _params: &Params) -> (MacroEnv, SimState<f64>) {
    let n_stk = spec.n_staked_markets.max(2.0);
    let n_unstk = (spec.n_markets - n_stk).max(6.0);

    // 5 Archetypes: 2 Staked Hubs (where banks operate branches) + 3 Unstaked Tiers
    // Expected monthly crisis rates calibrated from real 1700-1750 saves (~0.0013/mo total write-down rate before lev_risk)
    // so all 6 Ages settle at true interior equilibria rather than hitting the 10g bank floor clamp!
    let arch_specs: &[(&str, f64, f64, f64, f64, f64, f64)] = &[
        // (name, count, sup_share, dem_share, ong_risk, slump_risk, run_risk)
        ("StakedHub1", (n_stk * 0.35).max(1.0), 0.24, 0.28, 0.00055, 0.00050, 0.00018),
        ("StakedHub2", (n_stk * 0.65).max(1.0), 0.22, 0.24, 0.00070, 0.00060, 0.00022),
        ("UnstakedMaj", (n_unstk * 0.25).max(2.0), 0.24, 0.22, 0.00080, 0.00060, 0.00020),
        ("UnstakedSec", (n_unstk * 0.40).max(2.0), 0.20, 0.17, 0.00090, 0.00050, 0.00015),
        ("UnstakedFrt", (n_unstk * 0.35).max(2.0), 0.10, 0.09, 0.00075, 0.00040, 0.00010),
    ];

    let mut markets = Vec::with_capacity(5);
    let mut m_price = Vec::with_capacity(5);
    let mut m_stock = Vec::with_capacity(5);
    let mut m_util = Vec::with_capacity(5);
    let mut m_rate = Vec::with_capacity(5);

    for &(name, cnt, sup_sh, dem_sh, ong, slump, run) in arch_specs {
        let sup_per = spec.native_supply_total * sup_sh / cnt;
        let pot_pm_per = spec.potential_pm_demand_total * dem_sh / cnt;
        let oth_per = spec.other_demand_total * dem_sh / cnt;
        markets.push(MarketDriver {
            name: name.to_string(),
            weight: cnt,
            native_supply: sup_per,
            potential_pm_demand: pot_pm_per,
            base_other_demand: oth_per,
            avg_pe: spec.avg_pe,
            ongoing_crisis_rate: ong,
            slump_hazard_rate: slump,
            bank_run_rate: run,
            trade_share: (pot_pm_per * 0.5 + oth_per).max(0.5),
        });
        m_price.push(11.0);
        m_stock.push(sup_per * 0.25);
        m_util.push(0.80);
        m_rate.push(0.10);
    }

    // 4 Bank Cohorts (Top1, Major, Mid, Small) summing to spec.total_bank_cap
    let rem_cap = (spec.total_bank_cap - spec.top1_bank_cap).max(200.0);
    let rem_banks = (spec.n_banks - 1.0).max(3.0);
    let n_maj = (rem_banks * 0.12).max(1.0);
    let n_mid = (rem_banks * 0.30).max(1.0);
    let n_sml = (rem_banks - n_maj - n_mid).max(1.0);

    let cohorts: &[(&str, f64, f64, f64, [f64; 5])] = &[
        ("Top1Bank", 1.0, spec.top1_bank_cap, 0.30, [4.5, 2.5, 0.0, 0.0, 0.0]),
        ("MajorBanks", n_maj, rem_cap * 0.52 / n_maj, 0.35, [3.2, 2.2, 0.0, 0.0, 0.0]),
        ("MidBanks", n_mid, rem_cap * 0.32 / n_mid, 0.25, [1.8, 2.0, 0.0, 0.0, 0.0]),
        ("SmallBanks", n_sml, rem_cap * 0.16 / n_sml, 0.10, [0.8, 1.4, 0.0, 0.0, 0.0]),
    ];

    let mut banks = Vec::with_capacity(4);
    let mut b_gold = Vec::with_capacity(4);
    let mut b_vault = Vec::with_capacity(4);
    let mut b_ratio = Vec::with_capacity(4);
    let mut b_smooth = Vec::with_capacity(4);
    let mut b_sent = Vec::with_capacity(4);
    let mut b_cp_ema = Vec::with_capacity(4);

    for &(name, cnt, cap, loan_sh, br_w) in cohorts {
        let init_ratio = if cap > 10_000.0 { 0.90 } else if cap > 2_000.0 { 0.75 } else { 0.55 };
        let vault = cap * init_ratio;
        let gold = (cap - vault).max(50.0);
        let loans = spec.total_loans * loan_sh / cnt;
        banks.push(BankDriver {
            name: name.to_string(),
            count: cnt,
            age_tier: spec.age,
            leverage_bonus: if spec.age >= 4 { 0.15 } else { 0.05 },
            branch_weights: br_w.to_vec(),
            loans_receivable: loans,
            building_nav: (cap * 0.30).max(200.0),
            non_staking_margin: 0.0,
            target_payout_ratio: 0.50,
        });
        b_gold.push(gold);
        b_vault.push(vault);
        b_ratio.push(init_ratio);
        b_smooth.push((cap * 0.008).max(5.0));
        b_sent.push(1.0);
        b_cp_ema.push(11.0);
    }

    let env = MacroEnv {
        year: spec.year,
        world_vref: spec.world_vref,
        corp_mcap_total: spec.corp_mcap_total,
        markets,
        banks,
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
