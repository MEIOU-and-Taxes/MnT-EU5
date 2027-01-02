# MnT-EU5 Financial System Simulator & CI Balance Gate (`mnt-finance-sim`)

Standalone Rust simulator and zero-save CI checker for the MEIOU & Taxes EU5 financial ecosystem:
- **Credit Market & Bank Staking** across all 6 Ages (1362-1775), including Credit Supply/Demand (`S/D`) ratios, interest rates, bank vault compounding, and Bank Bourse share.
- **Bourse Limit Orderbook** (120-month discrete multi-agent micro-simulation: live bid-ask spread, book depth skew, turnover, fair-value tracking, zero-cross/zero-leak invariants).
- **Bank Lifecycle & Direct Loans** (150-year Private vs. State Bank population, crisis bailouts vs. mergers, direct sovereign loan spreads vs. estate loans and opportunity cost).
- **Charter Diplomacy** (50-year multi-realm simulation: deficit coverage, hostile leakage, human anti-spam rate).
- **Exact Stability & Sensitivity Analysis** (forward-mode dual-number Jacobians `J_x` and `J_theta`, spectral radius `rho(J_x)`, negative-feedback thermostat proofs, and 4 Age-6 stress tests).

## Quick Start

```bash
# Build release binary
cargo build --release --manifest-path tools/finance_sim/Cargo.toml

# Run full zero-save CI check against the current mod files (~40 ms)
tools/finance_sim/target/release/mnt-finance-sim ci-check \
  --mod-root . \
  --params tools/finance_sim/params.toml

# Run an instant A/B what-if test without editing game scripts
tools/finance_sim/target/release/mnt-finance-sim ci-check \
  --mod-root . \
  --params tools/finance_sim/params.toml \
  --set staking.denom_base=1150 \
  --set orderbook.brokerage_fee_rate=0.05

# Generate Markdown summary or interactive HTML report
tools/finance_sim/target/release/mnt-finance-sim ci-check \
  --mod-root . \
  --params tools/finance_sim/params.toml \
  --markdown report.md \
  --html report.html
```

## How Mod Constants Are Read

`mod_reader.rs` reads live values directly from the mod's `.txt` scripts (`MnT_credit.txt`, `MnT_credit_bank_ai.txt`, `MnT_stock_market_effects.txt`, `MnT_stock_market_values.txt`, `MnT_credit_financing.txt`, `MnT_credit_bank_interactions.txt`, `mnt_banking_charter.txt`) with no game-script refactoring required:

1. **Inline comment tags (highest priority):** adding `# @sim: <param_key>` on any line with a numeric assignment overrides the anchor parser (e.g. `divide = 1350 # @sim: staking.denom_base`).
2. **Script-anchor fallback:** if no `# @sim:` tag is present, the reader extracts the value using exact local script anchors.
3. **Defaults:** `params.toml` provides baseline defaults if a constant is not present on an older branch.

## Commands

| Command | Purpose |
| --- | --- |
| `ci-check` | Full zero-save balance & stability check across all 6 Ages, subsystems, thermostats, and stress tests. |
| `all-ages` | Detailed all-6-Age table with S/D ratios, Jacobian stability, and top parameter levers. |
| `ab` | Compare parameter presets or custom `--set` overrides head-to-head. |
| `jacobian` | Print exact Jacobian eigenvalues and top sensitivity levers (`dp*/dtheta`). |
| `optimize` | Solve for parameters hitting target Credit price and bank sizing bounds. |
| `validate` | Optional offline validation against real `.eu5` save files (not used in CI). |
