use crate::validate::ValidationReport;
use anyhow::Result;
use std::path::Path;

/// Render a self-contained T3-themed HTML validation + Jacobian eigenvalue + partial-derivative dashboard.
pub fn write_validation_dashboard(rep: &ValidationReport, out_path: &Path) -> Result<()> {
    let data_json = serde_json::to_string(rep)?;
    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: var(--font-sans, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif);
    color: var(--foreground, #e5e7eb);
    font-size: 12.5px;
    line-height: 1.45;
  }}
  .grid-kpi {{
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
    margin-bottom: 12px;
  }}
  .kpi {{
    background: var(--card, #18181b);
    border: 1px solid var(--border, #27272a);
    border-radius: var(--radius, 8px);
    padding: 12px 14px;
  }}
  .kpi-lbl {{
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--muted-foreground, #a1a1aa);
    margin-bottom: 4px;
  }}
  .kpi-val {{
    font-family: var(--font-mono, ui-monospace, monospace);
    font-size: 19px;
    font-weight: 700;
    color: var(--foreground, #f4f4f5);
  }}
  .kpi-val.good {{ color: var(--success, #34d399); }}
  .kpi-val.warn {{ color: var(--warning, #fbbf24); }}
  .kpi-val.bad {{ color: var(--destructive, #f87171); }}
  .kpi-sub {{
    font-size: 10.5px;
    color: var(--muted-foreground, #a1a1aa);
    margin-top: 3px;
  }}
  .card {{
    background: var(--card, #18181b);
    border: 1px solid var(--border, #27272a);
    border-radius: var(--radius, 8px);
    padding: 14px 16px;
    margin-bottom: 12px;
  }}
  .card h3 {{
    font-size: 13px;
    font-weight: 600;
    margin-bottom: 3px;
  }}
  .card p.sub {{
    font-size: 11px;
    color: var(--muted-foreground, #a1a1aa);
    margin-bottom: 10px;
  }}
  .grid-2 {{
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    margin-bottom: 12px;
  }}
  table {{
    width: 100%;
    border-collapse: collapse;
    font-family: var(--font-mono, ui-monospace, monospace);
    font-size: 11px;
  }}
  th, td {{
    padding: 5px 7px;
    text-align: right;
    border-bottom: 1px solid var(--border, #27272a);
  }}
  th {{
    color: var(--muted-foreground, #a1a1aa);
    font-weight: 600;
    font-family: var(--font-sans, sans-serif);
    font-size: 10.5px;
  }}
  td:first-child, th:first-child {{ text-align: left; }}
  .tag {{
    display: inline-block;
    padding: 1px 5px;
    border-radius: 4px;
    font-size: 9.5px;
    font-weight: 600;
  }}
  .tag-hold {{ background: rgba(59,130,246,0.18); color: #60a5fa; }}
  .tag-cal {{ background: rgba(161,161,170,0.15); color: #a1a1aa; }}
  svg {{ display: block; width: 100%; }}
  @media (max-width: 560px) {{
    .grid-kpi {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }}
    .grid-2 {{ grid-template-columns: 1fr; }}
  }}
</style>
</head>
<body>
  <div class="grid-kpi" id="kpis"></div>

  <div class="card">
    <h3>Out-of-Sample A/B Validation: Rust Simulator vs. Real Headless EU5 Saves</h3>
    <p class="sub">Calibration fitted on Control (5c070de4) + Rework (4e1b68fc); 4 holdout commits predicted blind by swapping params.toml only.</p>
    <div id="ab-chart" style="height:220px;"></div>
  </div>

  <div class="grid-2">
    <div class="card" style="margin-bottom:0">
      <h3>Jacobian Eigenvalues &amp; Stability Circle (Age 6)</h3>
      <p class="sub">Exact Dual64 dF/dx eigenvalues via Francis QR; all modes inside |&lambda;| &lt; 1 guarantee self-healing.</p>
      <div id="eig-chart" style="height:215px;"></div>
    </div>
    <div class="card" style="margin-bottom:0">
      <h3>Partial Derivatives: Top Parameter Elasticities</h3>
      <p class="sub">Exact Implicit Function Theorem (I - J_x)<sup>-1</sup> J_&theta; effect of +10% parameter nudge on Credit price (pp).</p>
      <div id="sens-chart" style="height:215px;"></div>
    </div>
  </div>

  <div class="card">
    <h3>A Priori A/B Forecast (1750 &rarr; 1800): Jacobian-Guided Age-6 Stabilizer</h3>
    <p class="sub">Testing apr_cap 14% &rarr; 11.5% + faster special-dividend recycling (ramp 180m &rarr; 90m) to pull &rho;(J<sub>x</sub>) &lt; 1.0 before touching any game script.</p>
    <div id="exp-chart" style="height:200px;"></div>
  </div>

  <div class="card" style="margin-bottom:0">
    <h3>Detailed Save-by-Save Validation Table</h3>
    <p class="sub">Credit price impact (pp), total staked capital, and Top-1 bank vault across calibration and blind holdout commits.</p>
    <div style="overflow-x:auto;"><table id="val-table"></table></div>
  </div>

<script>
const D = {data_json};
const C1 = 'var(--chart-1, #3b82f6)';
const C2 = 'var(--chart-2, #10b981)';
const C3 = 'var(--chart-3, #f59e0b)';
const C4 = 'var(--chart-4, #a855f7)';
const C5 = 'var(--chart-5, #f43f5e)';
const MUTED = 'var(--muted-foreground, #a1a1aa)';
const BORDER = 'var(--border, #27272a)';
const FG = 'var(--foreground, #f4f4f5)';

// 1. KPIs
const rho = D.jacobian_age6.eigen.spectral_radius;
const kpis = [
  {{
    lbl: 'Price Engine R²',
    val: D.system_id.price_r2.toFixed(3),
    cls: D.system_id.price_r2 >= 0.90 ? 'good' : 'warn',
    sub: `${{D.system_id.n_market_rows}} real market rows (k=${{D.system_id.price_target_k.toFixed(2)}})`
  }},
  {{
    lbl: 'Blind Holdout MAE',
    val: `${{D.holdout_credit_mae_pp.toFixed(1)}} pp`,
    cls: D.holdout_credit_mae_pp <= 4.5 ? 'good' : 'warn',
    sub: `Rank order: ${{D.rank_order_correct ? '100% PASS' : 'CHECK'}} (full ${{D.full_trajectory_credit_mae_pp.toFixed(1)}}pp)`
  }},
  {{
    lbl: 'Age-6 Spectral Radius',
    val: `ρ = ${{rho.toFixed(4)}}`,
    cls: rho < 1.0 ? 'good' : 'bad',
    sub: rho < 1.0 ? 'Self-healing (|λ| < 1)' : 'Unstable growth mode'
  }},
  {{
    lbl: 'A/B Top-1 Vault (1800)',
    val: `${{(D.ab_special_div_fix_1750_1800.baseline_top1_vault/1000).toFixed(0)}}k → ${{(D.ab_special_div_fix_1750_1800.candidate_top1_vault/1000).toFixed(0)}}k`,
    cls: 'good',
    sub: `Credit ${{D.ab_special_div_fix_1750_1800.baseline_credit_imp_pct.toFixed(1)}}% → ${{D.ab_special_div_fix_1750_1800.candidate_credit_imp_pct.toFixed(1)}}%`
  }}
];
document.getElementById('kpis').innerHTML = kpis.map(k => `
  <div class="kpi">
    <div class="kpi-lbl">${{k.lbl}}</div>
    <div class="kpi-val ${{k.cls}}">${{k.val}}</div>
    <div class="kpi-sub">${{k.sub}}</div>
  </div>`).join('');

// 2. Actual vs Predicted Credit Impact grouped bar chart
(() => {{
  const el = document.getElementById('ab-chart');
  const rows = D.rows.filter(r => r.mode === 'archetype');
  const W = 680, H = 220, ml = 44, mr = 16, mt = 14, mb = 58;
  const pw = W - ml - mr, ph = H - mt - mb;
  const maxY = Math.max(50, ...rows.flatMap(r => [r.actual_credit_imp_pct, r.pred_credit_imp_pct])) * 1.1;
  const minY = Math.min(0, ...rows.flatMap(r => [r.actual_credit_imp_pct, r.pred_credit_imp_pct]));
  const y = v => mt + ph * (1 - (v - minY) / (maxY - minY));
  const bw = pw / rows.length;
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  for (let t = 0; t <= 50; t += 10) {{
    if (t < minY || t > maxY) continue;
    const yy = y(t);
    svg += `<line x1="${{ml}}" y1="${{yy}}" x2="${{W-mr}}" y2="${{yy}}" stroke="${{BORDER}}" stroke-dasharray="2,3"/>`;
    svg += `<text x="${{ml-6}}" y="${{yy+3}}" text-anchor="end" fill="${{MUTED}}" font-size="9.5" font-family="monospace">+${{t}}%</text>`;
  }}
  rows.forEach((r, i) => {{
    const cx = ml + (i + 0.5) * bw;
    const barW = Math.min(18, bw * 0.34);
    const y0 = y(0);
    const yA = y(r.actual_credit_imp_pct), yP = y(r.pred_credit_imp_pct);
    const colP = r.is_holdout ? C3 : C2;
    svg += `<rect x="${{cx - barW - 1.5}}" y="${{Math.min(y0, yA)}}" width="${{barW}}" height="${{Math.abs(y0-yA)}}" rx="2" fill="${{C1}}" opacity="0.9"/>`;
    svg += `<rect x="${{cx + 1.5}}" y="${{Math.min(y0, yP)}}" width="${{barW}}" height="${{Math.abs(y0-yP)}}" rx="2" fill="${{colP}}" opacity="0.92"/>`;
    const shortLbl = r.run_name.replace('Holdout: ', '*');
    svg += `<text x="${{cx}}" y="${{H - mb + 14}}" text-anchor="end" transform="rotate(-24 ${{cx}} ${{H-mb+14}})" fill="${{r.is_holdout ? C3 : MUTED}}" font-size="9.5">${{shortLbl}}</text>`;
  }});
  // Legend
  svg += `<rect x="${{ml}}" y="2" width="10" height="8" rx="2" fill="${{C1}}"/><text x="${{ml+14}}" y="10" fill="${{MUTED}}" font-size="10">Actual EU5 Save</text>`;
  svg += `<rect x="${{ml+118}}" y="2" width="10" height="8" rx="2" fill="${{C2}}"/><text x="${{ml+132}}" y="10" fill="${{MUTED}}" font-size="10">Rust Sim (Calibration)</text>`;
  svg += `<rect x="${{ml+262}}" y="2" width="10" height="8" rx="2" fill="${{C3}}"/><text x="${{ml+276}}" y="10" fill="${{MUTED}}" font-size="10">Rust Sim (*Blind Holdout)</text>`;
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// 3. Eigenvalue Unit Circle
(() => {{
  const el = document.getElementById('eig-chart');
  const W = 310, H = 215, cx = 148, cy = 108, R = 78;
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  svg += `<circle cx="${{cx}}" cy="${{cy}}" r="${{R}}" fill="none" stroke="${{C2}}" stroke-dasharray="4,3" stroke-width="1.2" opacity="0.8"/>`;
  svg += `<line x1="${{cx-R-18}}" y1="${{cy}}" x2="${{cx+R+18}}" y2="${{cy}}" stroke="${{BORDER}}"/>`;
  svg += `<line x1="${{cx}}" y1="${{cy-R-14}}" x2="${{cx}}" y2="${{cy+R+14}}" stroke="${{BORDER}}"/>`;
  svg += `<text x="${{cx+R+4}}" y="${{cy-4}}" fill="${{MUTED}}" font-size="9" font-family="monospace">+1</text>`;
  svg += `<text x="${{cx-R-16}}" y="${{cy-4}}" fill="${{MUTED}}" font-size="9" font-family="monospace">-1</text>`;
  svg += `<text x="${{cx+4}}" y="${{cy-R-4}}" fill="${{MUTED}}" font-size="9" font-family="monospace">+i</text>`;
  D.jacobian_age6.eigen.eigenvalues.forEach(([re, im, mag]) => {{
    const x = cx + re * R;
    const y = cy - im * R;
    const col = mag >= 1.0 ? C5 : (mag >= 0.97 ? C3 : C1);
    svg += `<circle cx="${{x}}" cy="${{y}}" r="${{mag >= 0.97 ? 4.2 : 3.0}}" fill="${{col}}" opacity="0.9"/>`;
  }});
  svg += `<text x="10" y="${{H-6}}" fill="${{MUTED}}" font-size="9.5" font-family="monospace">max |λ| = ${{rho.toFixed(4)}} (${{D.jacobian_age6.eigen.eigenvalues.length}} states)</text>`;
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// 4. Partial-Derivative Tornado Bars (Top 8 levers)
(() => {{
  const el = document.getElementById('sens-chart');
  const rows = D.jacobian_age6.sensitivities.slice(0, 8);
  const W = 330, H = 215, ml = 124, mr = 38, mt = 10, mb = 18;
  const pw = W - ml - mr, ph = H - mt - mb;
  const maxAbs = Math.max(0.5, ...rows.map(r => Math.abs(r.d_credit_price_pct_per_10pct)));
  const zeroX = ml + 34 + (pw - 34) * 0.5;
  const halfSpan = (pw - 34) * 0.46;
  const rh = ph / rows.length;
  const shortMap = {{
    'tier_pe_counterbalance': 'pm_tier_pe_scale',
    'special_div_ramp_months': 'spec_div_ramp_m',
    'special_div_start_months': 'spec_div_start_m',
    'base_interest_rate': 'base_int_rate',
    'ai_apr_per_lev_threshold': 'ai_apr_lev_thr',
    'vault_draw_for_special': 'vault_spec_draw',
    'liquid_cash_cap_frac': 'div_cash_cap',
    'rf_anchor_credit_price': 'rf_credit_anchor'
  }};
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  svg += `<line x1="${{zeroX}}" y1="${{mt}}" x2="${{zeroX}}" y2="${{H-mb}}" stroke="${{MUTED}}" stroke-width="1"/>`;
  rows.forEach((r, i) => {{
    const v = r.d_credit_price_pct_per_10pct;
    const y = mt + i * rh + rh * 0.2;
    const bh = rh * 0.6;
    const bw = (Math.abs(v) / maxAbs) * halfSpan;
    const x = v >= 0 ? zeroX : zeroX - bw;
    const col = v >= 0 ? C5 : C2;
    const rawLbl = r.param.split('.')[1] || r.param;
    const lbl = shortMap[rawLbl] || rawLbl;
    svg += `<text x="${{ml-6}}" y="${{y + bh*0.75}}" text-anchor="end" fill="${{FG}}" font-size="9.5" font-family="monospace">${{lbl}}</text>`;
    svg += `<rect x="${{x}}" y="${{y}}" width="${{Math.max(1.5, bw)}}" height="${{bh}}" rx="2" fill="${{col}}" opacity="0.9"/>`;
    const tx = v >= 0 ? x + bw + 3 : x - 3;
    const anchor = v >= 0 ? 'start' : 'end';
    svg += `<text x="${{tx}}" y="${{y + bh*0.75}}" text-anchor="${{anchor}}" fill="${{MUTED}}" font-size="8.8" font-family="monospace">${{v >= 0 ? '+' : ''}}${{v.toFixed(2)}}</text>`;
  }});
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// 5. A/B Curve (1750 -> 1800 Top-1 Bank Vault)
(() => {{
  const el = document.getElementById('exp-chart');
  const ex = D.ab_special_div_fix_1750_1800;
  const W = 680, H = 200, ml = 54, mr = 24, mt = 18, mb = 28;
  const pw = W - ml - mr, ph = H - mt - mb;
  const maxV = Math.max(...ex.base_v1_curve, ...ex.cand_v1_curve, 100000) * 1.1;
  const x = i => ml + (i / Math.max(1, ex.years.length - 1)) * pw;
  const y = v => mt + ph * (1 - v / maxV);
  const pathOf = arr => arr.map((v, i) => `${{i===0?'M':'L'}}${{x(i).toFixed(1)}},${{y(v).toFixed(1)}}`).join(' ');
  let svg = `<svg viewBox="0 0 ${{W}} ${{H}}" height="${{H}}">`;
  for (let f = 0; f <= 4; f++) {{
    const val = maxV * f / 4;
    const yy = y(val);
    svg += `<line x1="${{ml}}" y1="${{yy}}" x2="${{W-mr}}" y2="${{yy}}" stroke="${{BORDER}}" stroke-dasharray="2,3"/>`;
    svg += `<text x="${{ml-6}}" y="${{yy+3}}" text-anchor="end" fill="${{MUTED}}" font-size="9.5" font-family="monospace">${{(val/1000).toFixed(0)}}k</text>`;
  }}
  [1750, 1760, 1770, 1780, 1790, 1800].forEach(yr => {{
    const xx = ml + ((yr - 1750) / 50) * pw;
    svg += `<text x="${{xx}}" y="${{H-8}}" text-anchor="middle" fill="${{MUTED}}" font-size="9.5" font-family="monospace">${{yr}}</text>`;
  }});
  svg += `<path d="${{pathOf(ex.base_v1_curve)}}" fill="none" stroke="${{C5}}" stroke-width="2.2" stroke-dasharray="5,3"/>`;
  svg += `<path d="${{pathOf(ex.cand_v1_curve)}}" fill="none" stroke="${{C2}}" stroke-width="2.5"/>`;
  svg += `<line x1="${{ml}}" y1="8" x2="${{ml+18}}" y2="8" stroke="${{C5}}" stroke-width="2" stroke-dasharray="4,2"/><text x="${{ml+22}}" y="11" fill="${{MUTED}}" font-size="10">Baseline 4e1b68fc (ρ=${{ex.baseline_rho.toFixed(4)}}): ${{(ex.baseline_top1_vault/1000).toFixed(1)}}k</text>`;
  svg += `<line x1="${{ml+275}}" y1="8" x2="${{ml+293}}" y2="8" stroke="${{C2}}" stroke-width="2.5"/><text x="${{ml+297}}" y="11" fill="${{MUTED}}" font-size="10">Stabilized Candidate (ρ=${{ex.candidate_rho.toFixed(4)}}): ${{(ex.candidate_top1_vault/1000).toFixed(1)}}k</text>`;
  svg += `</svg>`;
  el.innerHTML = svg;
}})();

// 6. Table
(() => {{
  const tbl = document.getElementById('val-table');
  let html = `<thead><tr>
    <th>Run / Save</th><th>Type</th><th>Mode</th>
    <th>Actual Credit</th><th>Pred Credit</th><th>Err (pp)</th>
    <th>Actual Staked</th><th>Pred Staked</th>
  </tr></thead><tbody>`;
  D.rows.forEach(r => {{
    const badge = r.is_holdout ? `<span class="tag tag-hold">HOLDOUT</span>` : `<span class="tag tag-cal">CAL</span>`;
    const errCol = Math.abs(r.err_credit_pp) <= 4.0 ? 'color:#34d399' : 'color:#fbbf24';
    html += `<tr>
      <td>${{r.run_name}}</td><td>${{badge}}</td><td>${{r.mode}}</td>
      <td>${{r.actual_credit_imp_pct>=0?'+':''}}${{r.actual_credit_imp_pct.toFixed(1)}}%</td>
      <td>${{r.pred_credit_imp_pct>=0?'+':''}}${{r.pred_credit_imp_pct.toFixed(1)}}%</td>
      <td style="${{errCol}}">${{r.err_credit_pp>=0?'+':''}}${{r.err_credit_pp.toFixed(1)}}</td>
      <td>${{(r.actual_staked_gold/1000).toFixed(1)}}k</td>
      <td>${{(r.pred_staked_gold/1000).toFixed(1)}}k</td>
    </tr>`;
  }});
  html += `</tbody>`;
  tbl.innerHTML = html;
}})();
</script>
</body>
</html>
"##
    );
    std::fs::write(out_path, html)?;
    Ok(())
}
