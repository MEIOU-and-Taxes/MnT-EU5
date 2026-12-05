---
status: accepted
---

# Credit 1→10 Redenomination and 12.5d Break-Even Financed Production Methods

We redenominated `credit` from a base price of `1` ducat to `10` ducats (`transport_cost: 0.15 → 1.5`, all existing Credit supply/demand quantities `÷ 10`, all price comparisons normalized to base `10`, and lending-quote buffer / AI deficit weights rescaled `10×`) and replaced the ad-hoc per-building financing PMs from commit `31b42657` with 356 formula-driven **Financed PMs** across 142 goods-producing buildings (2 Financing Slots on the 11 two-slot buildings), gated behind a new Renaissance **Financing** advance (`mnt_financing`, under `food_advance_renaissance`).

Each Financed PM scales its base Production Slot recipe's physical inputs and output by `25%` and sets its Credit input to `ceil_5(0.25 × (Base Output Value − Base Input Value) / 12.5)`. Dividing by `12.5` enforces a uniform **`12.5d` Credit break-even ceiling** across both thin-margin urban guilds and high-margin RGOs: at base price (`10d`), financed lines keep `20%` of their extra gross margin; at the price floor (`6.7d`), they keep `46.4%`; above `12.5d`, both urban buildings and RGOs turn unprofitable and automatically switch back to `mnt_no_credit_financing`, giving the Credit market a self-equilibrating demand valve. To keep the formula exception-free across all 356 recipes, 9 pre-existing negative-margin base PMs (`winery`, `winery_manufactory`, `brewery`, `beer_workshop`, `jewelry_guild`, `tools_guild`, `weapon_guild`) were restored to their vanilla margins by rescaling only their mismatched `fruit`/`stone`/`gold`/`silver` inputs (using `00_MnT_credit_base_pm_fixes.txt` so downstream `INJECT:` hooks apply afterward).

## Considered Options

- **Revenue-based Credit (`10%` of financed output value)**: Rejected because RGOs (~96% gross margin) stayed profitable even at the `40d` Credit price ceiling while urban guilds (~17–20% margin) turned off at `16.7d`, breaking uniform Credit-crunch sensitivity.
- **Notional-margin fallback on the 9 negative-margin base PMs**: Rejected in favor of restoring their vanilla base-price margins directly so gold/silver jewelry and fruit wine/beer work properly at base prices and all 356 Financed PMs share one exact formula.
- **Native `unlock_production_method` on `mnt_financing`**: Rejected because listing 356 PMs on one advance card floods the UI and still requires `potential`/`allow` checks to preserve the base PMs' own advance prerequisites. A boolean country modifier (`mnt_unlock_financing_production_methods`) paired with `potential` checks on each Financed PM keeps the advance card clean while strictly requiring both `mnt_financing` and each base PM's original unlocks.

## Consequences

- Any future Credit supply, demand, or price-threshold script must assume `default_market_price = 10` (price band `6.7d–40.0d`) rather than `1`.
- Adding or rebalancing a base PM on any of the 142 buildings requires regenerating its matching `mnt_fin_*` entry to preserve the `12.5d` break-even invariant.
- **Art TODOs (tracked in [Genny4Real1/MnT-EU5#2](https://github.com/Genny4Real1/MnT-EU5/issues/2))**:
  1. Create dedicated icons for the Financed PMs (`in_game/common/production_methods/MnT_credit_financing.txt`, currently inheriting each base PM's icon).
  2. Create a dedicated icon for the `mnt_financing` advance (`in_game/common/advances/MnT_credit_bank_advances.txt`, currently using `banking_advance`).
