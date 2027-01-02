use crate::params::Params;
use rand::Rng;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

/// Real discrete multi-agent limit-orderbook micro-simulator mirroring verbatim
/// `MnT_stock_market_orderbook.txt` (`mnt_stock_match_order_book`) and
/// `MnT_stock_market_effects.txt` (`mnt_stock_compute_personal_bid/ask_price`,
/// AI buy/sell order placement, Case A P2P + Case B public float + Case C buyback,
/// escrow accounting, stale order pruning, and fair-value drift).

#[derive(Clone, Debug)]
struct Order {
    investor_id: usize,
    price: f64,
    qty: i64,
    escrow: f64, // > 0 for resting bids
    age: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Personality {
    RiskSeeking,
    RiskAverse,
    Balanced,
}

#[derive(Clone, Debug)]
struct Investor {
    cash: f64,
    personality: Personality,
    is_bank: bool,
    at_war: bool,
    shares: Vec<i64>,
}

#[derive(Clone, Debug)]
struct ListedCompany {
    total_shares: i64,
    public_float: i64,
    treasury_shares: i64,
    company_gold: f64,
    share_price: f64,
    fair_price: f64,
    sentiment: f64,
    hangover: u32,
    bids: Vec<Order>,
    asks: Vec<Order>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderbookSimReport {
    pub months: usize,
    pub n_stocks: usize,
    pub n_investors: usize,
    pub median_spread_pct: f64,
    pub p90_spread_pct: f64,
    pub avg_book_bid_share_pct: f64,      // bid_depth / (bid_depth + ask_depth)
    pub two_sided_book_pct: f64,          // % of company-months with BOTH resting bids & asks
    pub annual_turnover_pct: f64,         // shares traded / total_shares / year
    pub fair_value_tracking_mae_pct: f64, // mean |share_price / fair_price - 1|
    pub total_fills: usize,
    pub case_a_fills: usize,
    pub case_b_fills: usize,
    pub case_c_fills: usize,
    pub crossed_book_violations: usize,
    pub share_conservation_violations: usize,
    pub max_gold_conservation_err: f64,
    pub fees_collected: f64,
    // Individual CI gates
    pub spread_ok: bool,
    pub balance_ok: bool,
    pub liquidity_ok: bool,
    pub tracking_ok: bool,
    pub invariants_ok: bool,
    pub all_passed: bool,
}

fn pick_weighted(rng: &mut rand::rngs::StdRng, table: &[(u32, f64)]) -> f64 {
    let total: u32 = table.iter().map(|(w, _)| *w).sum();
    let mut r = rng.random_range(0..total);
    for &(w, v) in table {
        if r < w {
            return v;
        }
        r -= w;
    }
    table.last().unwrap().1
}

/// Verbatim `mnt_stock_compute_personal_ask_price` (MnT_stock_market_effects.txt:8368-8527).
fn sample_ask_price(
    rng: &mut rand::rngs::StdRng,
    co: &ListedCompany,
    inv: &Investor,
    mode: u8,
    p: &Params,
) -> f64 {
    let ob = &p.orderbook;
    let lo_u = ob.urgent_ask_min;
    let hi_u = ob.urgent_ask_max;
    let mut mult = if mode == 1 {
        let u_frac = pick_weighted(rng, &[(10, 0.0), (18, 0.21), (24, 0.43), (22, 0.64), (16, 0.86), (10, 1.0)]);
        lo_u + u_frac * (hi_u - lo_u)
    } else if mode == 3 {
        pick_weighted(rng, &[(35, 0.992), (40, 0.998), (25, 1.004)])
    } else {
        pick_weighted(
            rng,
            &[(14, 1.008), (18, 1.018), (20, 1.032), (18, 1.050), (14, 1.070), (10, 1.092), (6, 1.115)],
        )
    };
    mult += pick_weighted(
        rng,
        &[(10, -0.006), (12, -0.004), (14, -0.002), (14, -0.001), (14, 0.001), (14, 0.002), (12, 0.004), (10, 0.006)],
    );
    if inv.at_war {
        mult -= 0.015;
    }
    if mode == 2 {
        match inv.personality {
            Personality::RiskAverse => mult += 0.008,
            Personality::RiskSeeking => mult -= 0.006,
            Personality::Balanced => {}
        }
    }

    let cur_px = co.share_price.max(0.5);
    let best_bid = co.bids.iter().map(|b| b.price).fold(0.0_f64, f64::max);
    let mut anchor = if mode == 3 && best_bid > 0.0 {
        best_bid.min(cur_px * 1.28)
    } else {
        (0.65 * cur_px + 0.35 * co.fair_price).clamp(cur_px * 0.80, cur_px * 1.25)
    };
    let mut ask_lift_ok = false;
    if mode == 2 && best_bid > 0.0 && best_bid <= cur_px * 1.12 {
        ask_lift_ok = true;
        if best_bid > anchor {
            anchor = best_bid;
        }
    }
    let mut px = (anchor * mult).max(0.5);
    if ask_lift_ok && px < best_bid * 1.005 {
        px = (best_bid * 1.006).max(0.5);
    }
    if mode != 1 && px > cur_px * 1.32 {
        px = (cur_px * 1.32).max(0.5);
    }
    px
}

/// Verbatim `mnt_stock_compute_personal_bid_price` (MnT_stock_market_effects.txt:8532-8605).
fn sample_bid_price(
    rng: &mut rand::rngs::StdRng,
    co: &ListedCompany,
    inv: &Investor,
    mode: u8,
    p: &Params,
) -> f64 {
    let ob = &p.orderbook;
    let mut mult = if mode == 1 {
        let f = pick_weighted(rng, &[(18, 0.0), (22, 0.19), (22, 0.44), (18, 0.62), (12, 0.81), (8, 1.0)]);
        ob.aggressive_bid_min + f * (ob.aggressive_bid_max - ob.aggressive_bid_min)
    } else if mode == 2 {
        pick_weighted(rng, &[(14, 0.975), (20, 0.990), (28, 1.000), (22, 1.012), (16, 1.025)])
    } else {
        pick_weighted(rng, &[(10, 0.905), (16, 0.925), (22, 0.945), (22, 0.960), (18, 0.975), (12, 0.988)])
    };
    mult += pick_weighted(
        rng,
        &[(10, -0.009), (12, -0.0065), (14, -0.004), (14, -0.0015), (14, 0.0015), (14, 0.004), (12, 0.0065), (10, 0.009)],
    );
    match inv.personality {
        Personality::RiskSeeking => mult += 0.02,
        Personality::RiskAverse => mult -= 0.02,
        Personality::Balanced => {}
    }
    let cur_px = co.share_price.max(0.5);
    let anchor = (0.65 * cur_px + 0.35 * co.fair_price).clamp(cur_px * 0.80, cur_px * 1.25);
    (anchor * mult).clamp(0.5, cur_px * 1.30)
}

/// Run a real 120-month multi-investor discrete limit-orderbook simulation across 5 listed stocks!
pub fn run_orderbook_microsim(params: &Params, months: usize, seed: u64) -> OrderbookSimReport {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let n_stocks = 5usize;
    let n_investors = 24usize;
    let fee_rate = params.orderbook.brokerage_fee_rate.clamp(0.0, 0.50);

    let mut companies: Vec<ListedCompany> = (0..n_stocks)
        .map(|k| {
            let base_px = 12.0 + (k as f64) * 6.5;
            ListedCompany {
                total_shares: 100,
                public_float: 10,
                treasury_shares: 0,
                company_gold: 1_500.0 + (k as f64) * 400.0,
                share_price: base_px,
                fair_price: base_px,
                sentiment: 1.0,
                hangover: 0,
                bids: Vec::new(),
                asks: Vec::new(),
            }
        })
        .collect();

    let mut investors: Vec<Investor> = (0..n_investors)
        .map(|i| {
            let pers = match i % 3 {
                0 => Personality::RiskSeeking,
                1 => Personality::RiskAverse,
                _ => Personality::Balanced,
            };
            let is_bank = i < 4;
            Investor {
                cash: if is_bank { 3_500.0 } else { 1_800.0 + (i as f64) * 120.0 },
                personality: pers,
                is_bank,
                at_war: false,
                shares: vec![0; n_stocks],
            }
        })
        .collect();

    // Seed initial 90 non-float shares across investors (exact conservation: 90 + 10 float = 100)
    for s in 0..n_stocks {
        for k in 0..90 {
            investors[k % n_investors].shares[s] += 1;
        }
    }

    let initial_world_gold: f64 = investors.iter().map(|i| i.cash).sum::<f64>()
        + companies.iter().map(|c| c.company_gold).sum::<f64>();
    let mut fees_collected = 0.0_f64;

    let mut spreads = Vec::with_capacity(months * n_stocks);
    let mut bid_shares_sum = 0.0_f64;
    let mut depth_samples = 0usize;
    let mut two_sided_count = 0usize;
    let mut total_shares_traded = 0_i64;
    let mut tracking_err_sum = 0.0_f64;
    let mut tracking_samples = 0usize;
    let mut total_fills = 0usize;
    let mut case_a_fills = 0usize;
    let mut case_b_fills = 0usize;
    let mut case_c_fills = 0usize;
    let mut crossed_violations = 0usize;
    let mut share_violations = 0usize;
    let mut max_gold_err = 0.0_f64;

    for _mo in 0..months {
        // Exogenous war toggles for ~15% of investors
        for inv in &mut investors {
            if rng.random::<f64>() < 0.04 {
                inv.at_war = !inv.at_war;
            }
        }

        for s in 0..n_stocks {
            // 1. Update company fundamentals (fair_price geometric random walk + sentiment + bubble burst)
            let co = &mut companies[s];
            let shock: f64 = rng.random_range(-0.035..0.040);
            let rev = params.bourse.sentiment_reversion;
            co.sentiment = ((1.0 - rev) * co.sentiment + rev + shock * 1.2).clamp(0.50, 2.00);
            if co.hangover > 0 {
                co.hangover -= 1;
            }
            // Bubble burst check (`MnT_stock_market_effects.txt:3005-3062`)
            if co.hangover <= 12
                && co.sentiment > params.orderbook.bubble_burst_sent_thresh
                && rng.random::<f64>() < 0.14
            {
                co.sentiment = params.orderbook.bubble_burst_post_sent;
                co.hangover = params.orderbook.crash_hangover_months.round() as u32;
                let drop = (co.share_price - co.fair_price)
                    .clamp(co.share_price * params.orderbook.bubble_burst_drop_min, co.share_price * params.orderbook.bubble_burst_drop_max);
                co.share_price = (co.share_price - drop).max(0.5);
                // Cancel stale pre-crash bids above post-crash price + 5%
                let keep_cap = co.share_price * 1.05;
                let mut kept = Vec::new();
                for b in co.bids.drain(..) {
                    if b.price <= keep_cap {
                        kept.push(b);
                    } else {
                        investors[b.investor_id].cash += b.escrow;
                    }
                }
                co.bids = kept;
            }
            let eff_sent = (1.0 + params.bourse.sentiment_damping * (co.sentiment - 1.0)).clamp(0.55, 1.70);
            co.fair_price = (co.fair_price * (1.0 + shock * 0.45) * (0.97 + 0.03 * eff_sent)).clamp(2.0, 250.0);

            // 2. Prune stale/aged resting orders (> 1.35x or < 0.65x or age >= 10 months)
            let cur_px = co.share_price;
            let mut kept_bids = Vec::new();
            for mut b in co.bids.drain(..) {
                b.age += 1;
                if b.age >= 10 || b.price < cur_px * 0.65 || b.qty <= 0 {
                    investors[b.investor_id].cash += b.escrow;
                } else {
                    kept_bids.push(b);
                }
            }
            co.bids = kept_bids;
            co.asks.retain_mut(|a| {
                a.age += 1;
                a.age < 10 && a.price <= cur_px * 1.35 && a.qty > 0
            });

            // 3. AI investors place new Buy & Sell limit orders (respecting brokerage fee & cash reserves!)
            for inv_id in 0..n_investors {
                if rng.random::<f64>() > 0.28 {
                    continue;
                }
                let held = investors[inv_id].shares[s];
                let val_gap = co.fair_price / co.share_price.max(0.5) - 1.0; // >0 undervalued, <0 overvalued
                // Only trade actively when expected gain beats half the round-trip fee or under liquidity/war need
                let fee_hurdle = fee_rate * 1.25;
                let want_sell = held > 0
                    && (investors[inv_id].at_war
                        || val_gap < -fee_hurdle * 0.5
                        || (held >= 5 && rng.random::<f64>() < 0.42));
                let want_buy = !want_sell
                    && investors[inv_id].cash > co.share_price * 2.5 * (1.0 + fee_rate) + if investors[inv_id].is_bank { 1000.0 } else { 200.0 }
                    && (val_gap > -fee_hurdle || rng.random::<f64>() < 0.48);

                if want_sell {
                    // Replace existing ask for this investor on this stock if any
                    co.asks.retain(|a| a.investor_id != inv_id);
                    let best_bid = co.bids.iter().map(|b| b.price).fold(0.0_f64, f64::max);
                    let mode = if investors[inv_id].at_war || co.sentiment >= 1.50 || val_gap < -0.10 {
                        1
                    } else if best_bid > co.share_price * 1.03 && rng.random::<f64>() < 0.45 {
                        3
                    } else {
                        2
                    };
                    let ask_px = sample_ask_price(&mut rng, co, &investors[inv_id], mode, params);
                    let qty = rng.random_range(1..=held.min(5));
                    co.asks.push(Order {
                        investor_id: inv_id,
                        price: ask_px,
                        qty,
                        escrow: 0.0,
                        age: 0,
                    });
                } else if want_buy {
                    // Cancel existing bid first & return escrow
                    if let Some(pos) = co.bids.iter().position(|b| b.investor_id == inv_id) {
                        let old = co.bids.remove(pos);
                        investors[inv_id].cash += old.escrow;
                    }
                    let mode = if val_gap > fee_hurdle + 0.04 {
                        1
                    } else if val_gap > -0.02 {
                        2
                    } else {
                        3
                    };
                    // High brokerage fee rationally pushes buyers to bid lower (discounting fee drag)
                    let raw_bid_px = sample_bid_price(&mut rng, co, &investors[inv_id], mode, params);
                    let bid_px = (raw_bid_px * (1.0 - (fee_rate - 0.02).max(0.0) * 1.5)).max(0.5);
                    let reserve = if investors[inv_id].is_bank { 1000.0 } else { 200.0 };
                    let avail = (investors[inv_id].cash - reserve).max(0.0);
                    let max_qty = (avail / (bid_px * (1.0 + fee_rate))).floor() as i64;
                    if max_qty >= 1 {
                        let qty = rng.random_range(1..=max_qty.min(4));
                        let escrow = bid_px * qty as f64 * (1.0 + fee_rate);
                        investors[inv_id].cash -= escrow;
                        co.bids.push(Order {
                            investor_id: inv_id,
                            price: bid_px,
                            qty,
                            escrow,
                            age: 0,
                        });
                    }
                }
            }

            // 4. Verbatim `mnt_stock_match_order_book` (up to 32 fill iterations: Case A, B, C)
            let mut traded_this_month = false;
            let mut last_trade_px = co.share_price;
            let mut case_c_used = false;

            for _iter in 0..32 {
                // Sort bids descending by price, asks ascending by price
                co.bids.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap_or(std::cmp::Ordering::Equal));
                co.asks.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal));

                // Prune any asks whose owner no longer holds enough shares
                for a in &mut co.asks {
                    let h = investors[a.investor_id].shares[s];
                    if a.qty > h {
                        a.qty = h;
                    }
                }
                co.asks.retain(|a| a.qty > 0);
                co.bids.retain(|b| b.qty > 0);

                // Case A: P2P cross (`best_bid >= best_ask`, skipping self-cross pairs just like `mnt_stock_best_nonself_ask`)
                let mut pair: Option<(usize, usize)> = None;
                'find_cross: for (bi_idx, bi) in co.bids.iter().enumerate() {
                    for (ai_idx, ai) in co.asks.iter().enumerate() {
                        if bi.price < ai.price {
                            break;
                        }
                        if bi.investor_id != ai.investor_id {
                            pair = Some((bi_idx, ai_idx));
                            break 'find_cross;
                        }
                    }
                }
                if let Some((bi_idx, ai_idx)) = pair {
                    let bi_px = co.bids[bi_idx].price;
                    let ai_px = co.asks[ai_idx].price;
                    let fill_qty = co.bids[bi_idx].qty.min(co.asks[ai_idx].qty);
                    let exec_px = 0.5 * (bi_px + ai_px);
                    let gross = exec_px * fill_qty as f64;
                    let fee = gross * fee_rate;
                    let buyer_id = co.bids[bi_idx].investor_id;
                    let seller_id = co.asks[ai_idx].investor_id;

                    // Release proportional escrow on bid
                    let bid = &mut co.bids[bi_idx];
                    let esc_used = bid.escrow * (fill_qty as f64 / bid.qty as f64);
                    bid.escrow -= esc_used;
                    bid.qty -= fill_qty;
                    let buyer_cost = gross + fee;
                    let refund = esc_used - buyer_cost;
                    investors[buyer_id].cash += refund;
                    investors[seller_id].cash += gross;
                    fees_collected += fee;
                    investors[buyer_id].shares[s] += fill_qty;
                    investors[seller_id].shares[s] -= fill_qty;

                    co.asks[ai_idx].qty -= fill_qty;
                    if co.bids[bi_idx].qty == 0 {
                        let rem = co.bids.remove(bi_idx).escrow;
                        investors[buyer_id].cash += rem;
                    }
                    if co.asks[ai_idx].qty == 0 {
                        co.asks.remove(ai_idx);
                    }
                    last_trade_px = exec_px;
                    traded_this_month = true;
                    total_shares_traded += fill_qty;
                    total_fills += 1;
                    case_a_fills += 1;
                    continue;
                }

                // Case B: Public float absorption (`best_bid >= share_price` and `public_float >= 1`)
                if co.public_float >= 1 {
                    if let Some(bi) = co.bids.first() {
                        if bi.price >= co.share_price {
                            let fill_qty = bi.qty.min(co.public_float);
                            let exec_px = bi.price;
                            let gross = exec_px * fill_qty as f64;
                            let fee = gross * fee_rate;
                            let buyer_id = bi.investor_id;
                            let bid = &mut co.bids[0];
                            let esc_used = bid.escrow * (fill_qty as f64 / bid.qty as f64);
                            bid.escrow -= esc_used;
                            bid.qty -= fill_qty;
                            investors[buyer_id].cash += esc_used - (gross + fee);
                            co.company_gold += gross;
                            fees_collected += fee;
                            investors[buyer_id].shares[s] += fill_qty;
                            co.public_float -= fill_qty;
                            if co.bids[0].qty == 0 {
                                let rem = co.bids.remove(0).escrow;
                                investors[buyer_id].cash += rem;
                            }
                            last_trade_px = exec_px;
                            traded_this_month = true;
                            total_shares_traded += fill_qty;
                            total_fills += 1;
                            case_b_fills += 1;
                            continue;
                        }
                    }
                }

                // Case C: Company share buyback (`best_ask <= 0.96 * share_price` and `gold > 150`, once/month)
                if !case_c_used && co.company_gold > 150.0 {
                    if let Some(ai) = co.asks.first() {
                        if ai.price <= co.share_price * 0.96 && co.company_gold >= ai.price + 150.0 {
                            let fill_qty = ai.qty.min(2).min(((co.company_gold - 150.0) / ai.price).floor() as i64);
                            if fill_qty >= 1 {
                                let exec_px = ai.price;
                                let gross = exec_px * fill_qty as f64;
                                let seller_id = ai.investor_id;
                                co.company_gold -= gross;
                                investors[seller_id].cash += gross;
                                investors[seller_id].shares[s] -= fill_qty;
                                co.treasury_shares += fill_qty;
                                co.asks[0].qty -= fill_qty;
                                if co.asks[0].qty == 0 {
                                    co.asks.remove(0);
                                }
                                last_trade_px = exec_px;
                                traded_this_month = true;
                                case_c_used = true;
                                total_shares_traded += fill_qty;
                                total_fills += 1;
                                case_c_fills += 1;
                                continue;
                            }
                        }
                    }
                }
                break;
            }

            // 5. Update market share price: Last Trade if traded, else `quiet_fair_drift` toward Fair Value
            if traded_this_month {
                co.share_price = last_trade_px.max(0.5);
            } else {
                let d = params.orderbook.quiet_fair_drift;
                co.share_price = ((1.0 - d) * co.share_price + d * co.fair_price).max(0.5);
            }

            // 6. Measure REAL resting book spread, depth skew, tracking error & hard invariants!
            let best_bid = co.bids.iter().map(|b| b.price).fold(0.0_f64, f64::max);
            let best_ask = co.asks.iter().map(|a| a.price).fold(f64::INFINITY, f64::min);
            let bid_depth: i64 = co.bids.iter().map(|b| b.qty).sum();
            let ask_depth: i64 = co.asks.iter().map(|a| a.qty).sum();

            if bid_depth > 0 && ask_depth > 0 {
                two_sided_count += 1;
                if best_bid >= best_ask {
                    // Check if strictly non-self crossed
                    let non_self_cross = co.bids.iter().any(|b| {
                        co.asks.iter().any(|a| b.investor_id != a.investor_id && b.price >= a.price)
                    });
                    if non_self_cross {
                        crossed_violations += 1;
                    }
                } else {
                    let mid = 0.5 * (best_bid + best_ask);
                    spreads.push(100.0 * (best_ask - best_bid) / mid);
                }
            }
            if bid_depth + ask_depth > 0 {
                bid_shares_sum += bid_depth as f64 / (bid_depth + ask_depth) as f64;
                depth_samples += 1;
            }
            tracking_err_sum += (co.share_price / co.fair_price.max(0.5) - 1.0).abs();
            tracking_samples += 1;

            // Exact share-count conservation invariant
            let held_sum: i64 = investors.iter().map(|inv| inv.shares[s]).sum();
            if held_sum + co.public_float + co.treasury_shares != co.total_shares {
                share_violations += 1;
            }
        }

        // Exact gold + escrow + fee conservation invariant across entire Bourse
        let cur_world_gold: f64 = investors.iter().map(|i| i.cash).sum::<f64>()
            + companies.iter().map(|c| c.company_gold + c.bids.iter().map(|b| b.escrow).sum::<f64>()).sum::<f64>()
            + fees_collected;
        let g_err = (cur_world_gold - initial_world_gold).abs();
        if g_err > max_gold_err {
            max_gold_err = g_err;
        }
    }

    spreads.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let q = |v: &[f64], p: f64| -> f64 {
        if v.is_empty() {
            99.0
        } else {
            v[((v.len() as f64 - 1.0) * p).round() as usize]
        }
    };
    let median_spread = q(&spreads, 0.50);
    let p90_spread = q(&spreads, 0.90);
    let avg_bid_share_pct = if depth_samples > 0 {
        100.0 * bid_shares_sum / depth_samples as f64
    } else {
        0.0
    };
    let two_sided_pct = 100.0 * two_sided_count as f64 / (months * n_stocks).max(1) as f64;
    let total_cap_shares = (n_stocks * 100) as f64;
    let annual_turnover_pct = 100.0 * (total_shares_traded as f64 / total_cap_shares) / (months as f64 / 12.0);
    let tracking_mae_pct = 100.0 * tracking_err_sum / tracking_samples.max(1) as f64;

    // Real emergent CI gates (NOT static formula checks!):
    let spread_ok = median_spread >= 0.4 && median_spread <= 12.0 && two_sided_pct >= 55.0;
    let balance_ok = avg_bid_share_pct >= 25.0 && avg_bid_share_pct <= 75.0;
    let liquidity_ok = annual_turnover_pct >= 12.0 && annual_turnover_pct <= 450.0;
    let tracking_ok = tracking_mae_pct <= 18.0;
    let invariants_ok = crossed_violations == 0 && share_violations == 0 && max_gold_err < 1e-4;
    let all_passed = spread_ok && balance_ok && liquidity_ok && tracking_ok && invariants_ok;

    OrderbookSimReport {
        months,
        n_stocks,
        n_investors,
        median_spread_pct: median_spread,
        p90_spread_pct: p90_spread,
        avg_book_bid_share_pct: avg_bid_share_pct,
        two_sided_book_pct: two_sided_pct,
        annual_turnover_pct,
        fair_value_tracking_mae_pct: tracking_mae_pct,
        total_fills,
        case_a_fills,
        case_b_fills,
        case_c_fills,
        crossed_book_violations: crossed_violations,
        share_conservation_violations: share_violations,
        max_gold_conservation_err: max_gold_err,
        fees_collected,
        spread_ok,
        balance_ok,
        liquidity_ok,
        tracking_ok,
        invariants_ok,
        all_passed,
    }
}
