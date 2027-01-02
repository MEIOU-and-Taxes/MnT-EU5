use anyhow::{Context, Result};
use memchr::memmem;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketSnapshot {
    pub id: u32,
    pub price: f64,
    pub impact: f64,
    pub supply: f64,
    pub demand_net: f64,
    pub building_demand: f64,
    pub pops_demand: f64,
    pub trade_demand: f64,
    pub temp_demand: f64,
    pub total_taken: f64,
    pub stockpile: f64,
    pub liq_offset: f64,
    pub loan_demand: f64,
    pub raw_demand: f64,
    pub eff_supply: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BankSnapshot {
    pub id: u32,
    pub is_state_bank: bool,
    pub gold: f64,
    pub staked_capital: f64,
    pub stake_ratio: f64,
    pub leverage: f64,
    pub staked_credit: f64,
    pub stake_monthly_income: f64,
    pub stake_monthly_loss: f64,
    pub loans_receivable: f64,
    pub nav: f64,
    pub market_cap: f64,
    pub smoothed_income: f64,
    pub sentiment: f64,
    pub last_div_pool: f64,
    pub total_branches: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveSnapshot {
    pub label: String,
    pub year: u32,
    pub path: String,
    pub world_vref: f64,
    pub markets: Vec<MarketSnapshot>,
    pub banks: Vec<BankSnapshot>,
    pub total_corp_mcap: f64,
    pub top1_corp_mcap: f64,
    pub summary: SaveSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveSummary {
    pub n_markets: usize,
    pub credit_price_weighted: f64,
    pub credit_impact_weighted_pct: f64,
    pub credit_native_supply: f64,
    pub credit_staked_supply: f64,
    pub credit_raw_demand: f64,
    pub credit_building_demand: f64,
    pub credit_net_demand: f64,
    pub credit_sd_ratio: f64,
    pub n_banks: usize,
    pub total_bank_gold: f64,
    pub total_bank_staked: f64,
    pub top1_bank_staked: f64,
    pub total_bank_loans: f64,
    pub total_bank_nav: f64,
    pub total_bank_mcap: f64,
    pub top1_bank_mcap: f64,
    pub bank_bourse_share_pct: f64,
    pub avg_stake_ratio: f64,
    pub total_stake_income_mo: f64,
    pub total_stake_loss_mo: f64,
    pub avg_leverage: f64,
}

#[inline]
fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    memmem::find(hay, needle)
}

fn parse_f64_after(blk: &[u8], key: &[u8]) -> Option<f64> {
    let idx = find_subslice(blk, key)?;
    let rest = &blk[idx + key.len()..];
    let mut end = 0usize;
    while end < rest.len() {
        let b = rest[end];
        if b.is_ascii_digit() || b == b'-' || b == b'.' || b == b'+' || b == b'e' || b == b'E' {
            end += 1;
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    std::str::from_utf8(&rest[..end]).ok()?.parse::<f64>().ok()
}

/// Extract an MnT scripted variable stored as `flag=<name>\n\t\t\tdata={\n\t\t\t\ttype=value\n\t\t\t\tidentity=<fixed*100000>`.
fn parse_var(blk: &[u8], name: &str) -> f64 {
    let mut pat = Vec::with_capacity(name.len() + 6);
    pat.extend_from_slice(b"flag=");
    pat.extend_from_slice(name.as_bytes());
    pat.push(b'\n');
    let mut offset = 0usize;
    while let Some(pos) = find_subslice(&blk[offset..], &pat) {
        let start = offset + pos + pat.len();
        let window = &blk[start..(start + 120).min(blk.len())];
        if find_subslice(window, b"type=value").is_some() {
            if let Some(raw) = parse_f64_after(window, b"identity=") {
                let v = raw / 100_000.0;
                if v.abs() < 1e10 {
                    return v;
                }
            }
        }
        offset = start;
    }
    // Also handle inline `flag=<name> data={ type=value identity=... }`
    let mut pat_sp = Vec::with_capacity(name.len() + 6);
    pat_sp.extend_from_slice(b"flag=");
    pat_sp.extend_from_slice(name.as_bytes());
    pat_sp.push(b' ');
    if let Some(pos) = find_subslice(blk, &pat_sp) {
        let start = pos + pat_sp.len();
        let window = &blk[start..(start + 120).min(blk.len())];
        if find_subslice(window, b"type=value").is_some() {
            if let Some(raw) = parse_f64_after(window, b"identity=") {
                let v = raw / 100_000.0;
                if v.abs() < 1e10 {
                    return v;
                }
            }
        }
    }
    0.0
}

fn find_section<'a>(data: &'a [u8], header: &[u8]) -> Option<&'a [u8]> {
    let start = find_subslice(data, header)?;
    let after = &data[start + header.len()..];
    // Find next top-level `\n<lowercase>={\n`
    let mut i = 0usize;
    while let Some(nl) = memchr::memchr(b'\n', &after[i..]) {
        let p = i + nl + 1;
        if p < after.len() && after[p].is_ascii_lowercase() {
            // Scan identifier
            let mut j = p;
            while j < after.len() && (after[j].is_ascii_lowercase() || after[j] == b'_') {
                j += 1;
            }
            if j + 2 < after.len() && &after[j..j + 3] == b"={\n" {
                return Some(&after[..p]);
            }
        }
        i = p;
    }
    Some(after)
}

fn split_numeric_entries<'a>(db: &'a [u8]) -> Vec<(u32, &'a [u8])> {
    let mut starts: Vec<(u32, usize, usize)> = Vec::with_capacity(512);
    let mut i = 0usize;
    while let Some(nl) = memchr::memchr(b'\n', &db[i..]) {
        let p = i + nl + 1;
        if p < db.len() && db[p].is_ascii_digit() {
            let mut j = p;
            while j < db.len() && db[j].is_ascii_digit() {
                j += 1;
            }
            if j + 2 < db.len() && &db[j..j + 3] == b"={\n" {
                if let Ok(id) = std::str::from_utf8(&db[p..j]).unwrap_or("0").parse::<u32>() {
                    starts.push((id, p, j + 3));
                }
            }
        }
        i = p;
    }
    let mut out = Vec::with_capacity(starts.len());
    for k in 0..starts.len() {
        let (id, _, body_start) = starts[k];
        let end = if k + 1 < starts.len() {
            starts[k + 1].1
        } else {
            db.len()
        };
        out.push((id, &db[body_start..end]));
    }
    out
}

pub fn parse_save(path: &Path, label: &str, year: u32) -> Result<SaveSnapshot> {
    let data = std::fs::read(path)
        .with_context(|| format!("failed to read save {}", path.display()))?;

    // 1. Global variables -> world_vref
    let world_vref = find_section(&data, b"\nvariables={\n")
        .map(|vsec| {
            let v = parse_var(vsec, "mnt_bank_stake_world_vref");
            if v > 50.0 { v } else { 1500.0 }
        })
        .unwrap_or(1500.0);

    // 2. Diplomacy -> state_bank subject IDs
    let mut state_bank_ids = std::collections::HashSet::<u32>::new();
    if let Some(dm) = find_section(&data, b"\ndiplomacy_manager={\n") {
        let mut off = 0usize;
        while let Some(pos) = find_subslice(&dm[off..], b"object=state_bank") {
            let back = (off + pos).saturating_sub(240);
            let win = &dm[back..off + pos];
            if let Some(sec) = parse_f64_after(win, b"second=") {
                let id = sec as u32;
                state_bank_ids.insert(id);
                state_bank_ids.insert(id & 0x00FF_FFFF);
            }
            off = off + pos + 17;
        }
    }

    // 3. Countries -> banks & commercial corps (parsed in parallel with Rayon)
    let mut banks = Vec::new();
    let mut total_corp_mcap = 0.0f64;
    let mut top1_corp_mcap = 0.0f64;
    if let Some(csec) = find_section(&data, b"\ncountries={\n") {
        if let Some(db_pos) = find_subslice(csec, b"\tdatabase={\n") {
            let entries = split_numeric_entries(&csec[db_pos..]);
            let parsed: Vec<(Option<BankSnapshot>, f64)> = entries
                .par_iter()
                .map(|&(cid, blk)| {
                    let is_bank = find_subslice(blk, b"object=banking_country").is_some();
                    if is_bank {
                        let gold = parse_f64_after(blk, b"\tgold=")
                            .or_else(|| parse_f64_after(blk, b" gold="))
                            .unwrap_or(0.0);
                        let staked = parse_var(blk, "mnt_bank_staked_capital");
                        let ratio = parse_var(blk, "mnt_bank_stake_ratio");
                        let lev = {
                            let l = parse_var(blk, "mnt_bank_stake_leverage");
                            if l > 0.1 { l } else { 0.70 }
                        };
                        let stk_cr = parse_var(blk, "mnt_bank_stake_total_credit");
                        let stk_inc = parse_var(blk, "mnt_bank_stake_monthly_income");
                        let stk_loss = parse_var(blk, "mnt_bank_stake_monthly_loss");
                        let loans = parse_var(blk, "mnt_stock_loans_receivable_cached");
                        let nav = parse_var(blk, "mnt_stock_nav_cached");
                        let mcap = parse_var(blk, "mnt_stock_market_cap");
                        let smooth_inc = parse_var(blk, "mnt_stock_smoothed_income");
                        let sentiment = {
                            let s = parse_var(blk, "mnt_stock_sentiment");
                            if s > 0.1 { s } else { 1.0 }
                        };
                        let last_div = parse_var(blk, "mnt_stock_last_div_pool");
                        let tot_br = parse_var(blk, "mnt_bank_stake_total_branches");
                        let is_sb = state_bank_ids.contains(&cid)
                            || state_bank_ids.contains(&(cid & 0x00FF_FFFF));
                        return (
                            Some(BankSnapshot {
                                id: cid,
                                is_state_bank: is_sb,
                                gold,
                                staked_capital: staked,
                                stake_ratio: ratio,
                                leverage: lev,
                                staked_credit: stk_cr,
                                stake_monthly_income: stk_inc,
                                stake_monthly_loss: stk_loss,
                                loans_receivable: loans,
                                nav,
                                market_cap: mcap,
                                smoothed_income: smooth_inc,
                                sentiment,
                                last_div_pool: last_div,
                                total_branches: tot_br,
                            }),
                            0.0,
                        );
                    }
                    // Non-bank listed Bourse company?
                    if find_subslice(blk, b"mnt_stock_market_cap").is_some() {
                        let listed = parse_var(blk, "mnt_stock_is_listed");
                        if listed >= 0.5 {
                            let mcap = parse_var(blk, "mnt_stock_market_cap");
                            return (None, mcap.max(0.0));
                        }
                    }
                    (None, 0.0)
                })
                .collect();

            for (mb, cm) in parsed {
                if let Some(b) = mb {
                    banks.push(b);
                } else if cm > 0.0 {
                    total_corp_mcap += cm;
                    if cm > top1_corp_mcap {
                        top1_corp_mcap = cm;
                    }
                }
            }
        }
    }

    // 4. Markets -> credit breakdown + temporary demand scales (parallel)
    let mut markets = Vec::new();
    if let Some(msec) = find_section(&data, b"\nmarket_manager={\n") {
        if let Some(db_pos) = find_subslice(msec, b"\tdatabase={\n") {
            let entries = split_numeric_entries(&msec[db_pos..]);
            markets = entries
                .par_iter()
                .filter_map(|&(mid, blk)| {
                    let gpos = find_subslice(blk, b"\tgoods={\n")?;
                    let gtail = &blk[gpos..];
                    let gend = find_subslice(gtail, b"\n\t}\n").unwrap_or(gtail.len());
                    let gblk = &gtail[..gend];
                    let cpos = find_subslice(gblk, b"\n\t\tcredit={\n")?;
                    let ctail = &gblk[cpos + 12..];
                    let cend = find_subslice(ctail, b"\n\t\t}\n").unwrap_or(ctail.len());
                    let cblk = &ctail[..cend];

                    let supply = parse_f64_after(cblk, b"\n\t\t\tsupply=").unwrap_or(0.0);
                    let demand_net = parse_f64_after(cblk, b"\n\t\t\tdemand=").unwrap_or(0.0);
                    if supply < 0.01 && demand_net < 0.01 {
                        return None;
                    }
                    let price = parse_f64_after(cblk, b"price=").unwrap_or(10.0);
                    let impact = parse_f64_after(cblk, b"\n\t\t\timpact=").unwrap_or(0.0);
                    let total_taken = parse_f64_after(cblk, b"\n\t\t\ttotal_taken=").unwrap_or(0.0);
                    let stockpile = parse_f64_after(cblk, b"\n\t\t\tstockpile=").unwrap_or(0.0);

                    let (pops_d, trade_d, bldg_d, temp_d) = if let Some(dpos) = find_subslice(cblk, b"demanded={\n") {
                        let dtail = &cblk[dpos..];
                        let dend = find_subslice(dtail, b"\n\t\t\t}\n").unwrap_or(dtail.len().min(300));
                        let dblk = &dtail[..dend];
                        (
                            parse_f64_after(dblk, b"Pops=").unwrap_or(0.0),
                            parse_f64_after(dblk, b"Trade=").unwrap_or(0.0),
                            parse_f64_after(dblk, b"Building=").unwrap_or(0.0),
                            parse_f64_after(dblk, b"Temporary=").unwrap_or(0.0),
                        )
                    } else {
                        (0.0, 0.0, 0.0, 0.0)
                    };

                    // Extract temporary demands on this market (`mnt_bank_liquidity_supply1/2`, `mnt_credit_loan_demand1/2`)
                    let mut liq_offset = 0.0f64;
                    let mut loan_demand = 0.0f64;
                    for tag in [b"mnt_bank_liquidity_supply1".as_slice(), b"mnt_bank_liquidity_supply2".as_slice()] {
                        if let Some(p) = find_subslice(blk, tag) {
                            let lo = p.saturating_sub(120);
                            let hi = (p + 140).min(blk.len());
                            if let Some(sc) = parse_f64_after(&blk[lo..hi], b"scale=") {
                                liq_offset += sc.max(0.0);
                            }
                        }
                    }
                    for tag in [b"mnt_credit_loan_demand1".as_slice(), b"mnt_credit_loan_demand2".as_slice()] {
                        if let Some(p) = find_subslice(blk, tag) {
                            let lo = p.saturating_sub(120);
                            let hi = (p + 140).min(blk.len());
                            if let Some(sc) = parse_f64_after(&blk[lo..hi], b"scale=") {
                                loan_demand += sc.max(0.0);
                            }
                        }
                    }

                    let raw_demand = (demand_net + liq_offset).max(0.0);
                    let eff_supply = (supply + liq_offset).max(0.0);

                    Some(MarketSnapshot {
                        id: mid,
                        price,
                        impact,
                        supply,
                        demand_net,
                        building_demand: bldg_d,
                        pops_demand: pops_d,
                        trade_demand: trade_d,
                        temp_demand: temp_d,
                        total_taken,
                        stockpile,
                        liq_offset,
                        loan_demand,
                        raw_demand,
                        eff_supply,
                    })
                })
                .collect();
        }
    }

    // Aggregate summary
    let mut sum_sup = 0.0;
    let mut sum_stk_sup = 0.0;
    let mut sum_raw_dem = 0.0;
    let mut sum_bldg_dem = 0.0;
    let mut sum_net_dem = 0.0;
    let mut w_imp = 0.0;
    let mut w_price = 0.0;
    for m in &markets {
        sum_sup += m.supply;
        sum_stk_sup += m.liq_offset;
        sum_raw_dem += m.raw_demand;
        sum_bldg_dem += m.building_demand;
        sum_net_dem += m.demand_net;
        let w = m.demand_net.max(0.01);
        w_imp += m.impact * w;
        w_price += m.price * w;
    }

    let n_banks = banks.len();
    let total_bank_gold: f64 = banks.iter().map(|b| b.gold).sum();
    let total_bank_staked: f64 = banks.iter().map(|b| b.staked_capital).sum();
    let top1_bank_staked: f64 = banks.iter().map(|b| b.staked_capital).fold(0.0, f64::max);
    let total_bank_loans: f64 = banks.iter().map(|b| b.loans_receivable).sum();
    let total_bank_nav: f64 = banks.iter().map(|b| b.nav).sum();
    let total_bank_mcap: f64 = banks.iter().map(|b| b.market_cap).sum();
    let top1_bank_mcap: f64 = banks.iter().map(|b| b.market_cap).fold(0.0, f64::max);
    let avg_stake_ratio = if n_banks > 0 {
        banks.iter().map(|b| b.stake_ratio).sum::<f64>() / n_banks as f64
    } else {
        0.0
    };
    let avg_leverage = if n_banks > 0 {
        banks.iter().map(|b| b.leverage).sum::<f64>() / n_banks as f64
    } else {
        1.0
    };
    let total_stake_income_mo: f64 = banks.iter().map(|b| b.stake_monthly_income).sum();
    let total_stake_loss_mo: f64 = banks.iter().map(|b| b.stake_monthly_loss).sum();
    let bank_bourse_share_pct = if total_bank_mcap + total_corp_mcap > 1.0 {
        100.0 * total_bank_mcap / (total_bank_mcap + total_corp_mcap)
    } else {
        0.0
    };

    let summary = SaveSummary {
        n_markets: markets.len(),
        credit_price_weighted: w_price / sum_net_dem.max(0.01),
        credit_impact_weighted_pct: 100.0 * w_imp / sum_net_dem.max(0.01),
        credit_native_supply: sum_sup,
        credit_staked_supply: sum_stk_sup,
        credit_raw_demand: sum_raw_dem,
        credit_building_demand: sum_bldg_dem,
        credit_net_demand: sum_net_dem,
        credit_sd_ratio: sum_sup / sum_net_dem.max(0.01),
        n_banks,
        total_bank_gold,
        total_bank_staked,
        top1_bank_staked,
        total_bank_loans,
        total_bank_nav,
        total_bank_mcap,
        top1_bank_mcap,
        bank_bourse_share_pct,
        avg_stake_ratio,
        total_stake_income_mo,
        total_stake_loss_mo,
        avg_leverage,
    };

    Ok(SaveSnapshot {
        label: label.to_string(),
        year,
        path: path.display().to_string(),
        world_vref,
        markets,
        banks,
        total_corp_mcap,
        top1_corp_mcap,
        summary,
    })
}
