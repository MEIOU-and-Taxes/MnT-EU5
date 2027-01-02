# Release
#### Balancing
- Remove location building limit
- Changes to industry-specialization urban rights
  - Urban Rights for industry specialization now completely uncap their associated industry levels rather than giving inherent production bonuses/maluses
  - The Borough Privileges advance, which unlocks generic specialization Urban Rights, has been moved from the Age of Discovery to the Age of Renaissance (banking tree) so it is available earlier
- Change scaling production efficiency to 1% per additional building level, not modified by current age
- Buildings that only boost the output of goods in their location, without producing anything themselves, are now Infrastructure buildings: mercury patios, smelters, windmills, sawmills and the special buildings doing the same. They are no longer left unstaffed by employment systems that staff the most profitable buildings first, and they moved out of other building categories, which also affects the categories' triggers.
- China institutional and Red Turban Rebellions balancing
  - Added Imperial Literati Administration (Middle Kingdom leader) and Chinese Provincial Administration (independent Chinese-group tags with 40+ locations) auto modifiers to lower court and stability overhead and improve road proximity, at the cost of stronger gentry (Nobles) estate power
  - Reworked the 4 Chinese bureaucracies so any Middle Kingdom leader can use them, tuned maintenance to 0.3% of economic base, and added court/stability efficiency bonuses when funded
  - Middle Kingdom tribute gifts now only pay direct members/tributaries (excluding sub-tusi/subjects of subjects) at 25% of monthly income, and require at least 3 tributaries for the positive Celestial Authority bonus
  - Added 5 historical starting Yuan branch secretariat governors (Kaifeng, Jingzhao, Chengdu, Jiangxia, Nanchang) and opened Zhixian magistrates to 40+ location Chinese states with small monthly control and courier speed bonuses
  - Exempted Yuan in Age 1 and active Red Turban Rebellions contenders from generic Decline of Empire, added Mongolian language to the Warring State reform, lowered China restoration (`CHI_f`) to 60% of China Proper (for Chinese, Jurchen, and Mongolian cultures), and exiled rump Yuan on RTR timeout so the Mandate can be restored
  - Fixed Red Turban Rebellions Mandate victory checking Middle Kingdom members instead of China Proper and ensured the victor receives the Mandate even if Yuan fails to form Northern Yuan; restored area-level Rein in Area with a 10-year modifier and added +15 cultures capacity to Chinese Provincial Administration
  - Added Provincial Administration Commissions (50 proximity, 4 Crown salary, +35% local gentry power, bankruptcy-proof) for Yuan's 7 historical provincial seats and Chinese unifiers, restored on Mandate claim
#### Bugfixes
- Fixed a bug where foreign buildings could drain the local population into banks and companies; corporate BBNs now use regional zero-pop corporate cultures


### Initial test-release v0.1

Date: 21/05/2026 

#### Features

- RGOs are replaced by buildings
  - More in a separate section below
- Naval levies  
  - Ship Building advance in age of traditions also unlocks Levy cog  
  - Levy cog, burgher levy appearing in locations having a wharf, scales with 0.2% of burghers  
  - Add new naval levies for later ages  
- Centers of Importance:
  - Added back the feature from older M&T version in a refactored version, 4 center tiers (local, regional, continental, world) for the 4 categories (trade, production, culture, education)
  - Each type has an associated score dependent on multiple factors and an absolute minimum threshold per tier.
  - Additionally, per geographical area only one center of each tier can exist.
  - Each location center tier gives bonuses to the location.
- Goods Domestic Production (proxy for GDP goods domestic product ), sum of goods value * amount

#### RGO Substitution
  - RGOs are fully replaced by buildings
  - Basegame RGO sizes hard-locked to zero by removing all base RGO size
  - Added new RGO replacement buildings, localized them, gave them the pictures of the previous RGOs
  - Buildings that have similar functionality as RGOs are now merged
    - E.g. clay/sand pits, Lumbermills, fruit orchards etc. got merged into the RGO-building
  - Balance changes done with calculation in excel spreadsheet, balance is still a bit rough but should mostly work fine
  - Adapted global RGO size modifiers and RGO ouput modifiers to both affect the maximum amount available of our RGO buildings in Locations
  - Avoided promoting tribal pops to fill RGO vacancies at the start

#### Bugfixes

- Fix diplomatic spending not transferring gold to nobles estate
- Stability map mode works
- Backend error fixes 

#### Balancing

- Estates pay building maintenance split by estate power; estate-assigned buildings are charged in full to the owning estate.
- Inflation now affects building maintenance through building_upkeep_multiplier instead of building_upkeep_efficiency.
- Vanilla yearly building maintenance increase (years_since_game_start) removed.
- All sources of building_upkeep_efficiency removed and rebalanced.
- Building maintenance tooltip now shows the distribution paid by each estate, with hover breakdowns for shared pool vs estate-specific costs.
- Reduced use of masonry by granaries.
- Reduced use of tools by lumber mills.
- Higher literacy lowers stability.
- Peasant percentage improves stability.
- Buffed cabinet stability improving action.
- Stability effects prosperity negatively as well as positively.
- Reduced stability cost of destroying markets.
- Reduced stability cost of revoking privileges.
- Made hiring new characters scale somewhat less with income.
- Local population growth removed from having positive food.
- Major vassal swarm nerf, vassals will now require managing and will use their full power to consider their loyalty.
- Capital Location gives no max control or population capacity anymore.
- Remove enslavement of all non-state-religion pops from Muslim countries on game startup
- Tribes estate satisfaction now goes down proportional to average development
- Block tribal governments (tribes and steppe hordes) from settling their tribes
- Tribal strongholds privilege now improves rural control instead of making it worse
- AI now has better non-royal marriage logic so that dynasties don't die out nearly as often due to refusal to wed

##### Diplomacy

- Steal map’s antagonism bomb will not impact the robbed tag, but the discovered place  
- Sabotage reputation spy network cost: 5 → 10  
- Sow discontent & Corrupt officials diplomatic actions’ cost in gold will scale 10X slower and will be between 60-360 yearly
- Stealing maps now incurs an opinion penalty with the nation that the maps are stolen from, instead of an antagonism bomb on the place the maps are about. 
- Culture conversion cabinet action will be prevented for subjects of the same culture as the top overlord  
- Ask for money country interaction  
  - Cannot put the recipient in debt anymore  
  - Having loans will encourage AI to request help  
  - Sender receives 5 prestige, while receiver loses 10  
  - AI will only accept if the requester is poor and if the requester will not get richer than the AI

##### Economy

- Income lost due to control shortfall is given to the estates (for >0 control locations it is exact, for =0 locations it uses an approximation for potential tax base)
- Diplomatic spending gives to the noble estate 50% of it   
- 0.5 building cap levels are now given per 1K pops rather than per 100K  
- The bailiff building is also allowed in towns and cities  
- The wharf building monthly sailor output: 1 → 6
- Made rural buildings be buildable in any kind of location
- Irrigation is only buildable where there is not enough rainfall
- Control  
  - Proximity affects control at a rate of 75% → 50%  
  - Proximity cost reduced by 20-30%  
    - Proximity Cost through Maritime: 5 → 4  
    - Proximity Cost through Open Sea: 30 → 24  
    - Proximity Cost through Roads: 20 → 15  
    - Proximity Cost through Land: 40 → 30  
    - Proximity Cost through Port: 40 → 30  
    - Proximity Cost of going upstream along a River: 30 → 11
    - Proximity Cost of going downstream along a River: 10 → 11  
    - Proximity Cost on Frozen Water: 20 → 15  
  - Roads  
    - Build cost scaled & maintenance market demands scaled  
      - Gravel roads: 2X
      - Paved roads: 3X  
      - Modern roads: 10X  
      - Railroads: 50X
    - Maintenance cost is 3X higher, rebalanced ratios & non-gravel roads need wood
- Market  
  - Market access cost of rivers equalized up and downstream from 0.9 → 0.7
  - Sliders generate market demand:  
    - Cost of the Court: furniture, jewelry, glass, fine cloth, cloth, leather, weaponry, books, paper
    - Diplomatic expenses: paper, jewelry
  - Can destroy markets even if there are temporary demands
- RGO maximums significantly reduced in early game, with amount rising up closer to vanilla levels lategame.
- Massive rework of the food system, focused on tying up much more of the early game population in food production as peasants.
  - Farming villages  
    - Are split into common pastures & the new farming villages  
    - They are given at game start based on starting peasant population  
    - Cannot be built/generated on sparse terrain  
    - Monthly food: 15 → 10  
  - Subsistence agriculture output: 0.8 → 1.1  
  - Rebalanced food consumption:  
    - Nobles: 20 → 5  
    - Clergy: 5 → 3  
    - Burghers: 4 → 2  
    - Soldiers: 5 → 2  
  - Cities give:  
    - Local food capacity: 500 → 400  
    - Local food production: \-33% → \-25%  
  - RGOs provide less food
- Estate buildings:  
  - Toll castle:  
    - No longer give fort defense value of 25%  
    - Give local noble food consumption of 10%  
    - Give local merchant power of 10%  
  - Noble villa:  
    - Possible nobles: 10 → 20  
    - Local noble food consumption: 20% → 10%  
  - Burgher mansion:  
    - Give Possible Burghers value of 20  
    - Local burgher food consumption: 20% → 10%
- Transhumant wool pasture:
  - Building representing nomadic husbandry
  - Produces wool while also boosting tribe estate power and reducing tribe promotion
  - Restricted to only areas where these made sense (South America, Africa outside of tsetse fly areas, Europe, Asia outside of Indonesia and Japan)
- Sand input added to several production methods, including masonry, weapons, and tools.
- Estate built buildings do not consume goods directly, now add pop to consume goods for them.
- Added new PMs to charcoal allowing it to be built in woods/jungles and forests without requiring lumber, and to naval supplies allowing you to build without tin (and removed the copper requirement)
- Spawn 1 more Marketplace per town/city to facilitate early-game trade
  - increase Marketplace cap by one per town/city to make sure these extra building levels are supported
- Significantly reduce Trade Maintenance base to facilitate more trade; especially given that our base prices for goods are lower than Vanilla's
- All good prices rebalanced to 50% of vanilla values, with a few exceptions.
- 'Land' good added as a base resource created by development, consumed by basic buildings that require land development.
- Halved ducat prices for army/navy and doubled their goods-demand
- price impact from trade now 0.8/0.75 from vanilla 0.25/0.75 for burgher/state trade
- Require less profit for AI trade to happen per used merchant capacity, to compensate for lower price levels
- Reworked how trade flows
	-rivers equalized in direction
- Moved 25% of the Age of Discovery Iron Output boost to Age of Renaissance Gunpowder advance
- Removed sand prerequisite from most of industries, transformed sand to silica sand for glassmaking and metallurgy
- Reduced number of glass production buildings from 6 to 1 for indian town setup profile
- Introducing new PM's for iron and bog iron RGO buildings to replace some large % output modifiers
- Scales the construction cost of mining RGO's by 110% per level
- Ups the base level of RGO possible, shift ideal multiplier to base dev scaling.
- Remove the market attraction impact from prestige, trade income vs tax base and staffed building levels to stabalize market size
- Reduced market attraction from trade attraction buildings by roughly half. Whilst increasing effects of same province/area so markets don't get too small and crowded out by others.
##### Population

- Cored locations' population growth is not restricted to those of primary culture anymore  
- Added an always active pop demotion speed modifier (200% of pop promotion speed) 
- Pops (except slaves) have all now natural growth, not only peasants
- Pop Promotion Speed:  
  - Locations will naturally give a local promotion speed of 10 → 5  
  - Universities’ local pop promotion speed: 10 → 5  
  - Control does not affect population promotion speed anymore [(issue)](https://github.com/MEIOU-and-Taxes/MnT-EU5/issues/8)  
  - Unemployed Slave Promotion: 10 → 20 (To prevent massive unused slave populations in africa)  
- Pop Assimilation Speed:  
  - Base assimilation speed is now relative instead of absolute  
    - It will require 400+ years to fully assimilate  
  - 100% Devastation leads to \-100% Pop Assimilation Speed  
  - Rural settlements get \-50% Pop Assimilation Speed  
  - Promote culture cabinet action:  
    - Pop Assimilation Speed: 40 → 12  
    - Cannot be used when the country has an overlord, has limited diplomacy (e.g. is a fiefdom) and shares the same primary culture as the top overlord  
- Pop Conversion speed  
  - Base conversion speed is now relative instead of absolute  
    - It will require 200+ years to fully convert
- Tribesmen pops now have same share of the tax base as peasants
- Stop randomly spawning Eunuch children
- Added tribes to the Steppe


##### Religion

- Religion opinion satisfaction: 0.05 → 0.02  
- Tolerance on satisfaction scale: 0.05 → 0.02  
- Orthodox religious opinions:  
  - Catholic: positive → negative  
  - Sunni: enemy → negative  
  - Shia: enemy → negative

##### Politics
- Base Estate Power split
  - Commoners (Peasants) estate power per pop: 0.025 → 0.2
  - Dhimmi estate power per pop: 0.02 → 0.1
  - Tribes estate power per pop: 0.01 → 0.2
  - Cossacks estate power per pop: 0.02 → 0.2
  - Burghers estate power per pop: 2 → 3
- Dhimmi estate privileges:  
  - ‘Abrahamic communities’
    - No longer reduce local Unrest by 0.1  
    - Tolerance of Heathen Beliefs: 1 → 2  
    - Tolerance of the True Faith: \-0.5 (New)  
    - Impact on Dhimmi estate power: +100% → +50%
  - ‘Promote tolerance’ 
    - Tolerance of Heathen Beliefs: 1 → 2  
    - Tolerance of the True Faith: \-0.5 (New)  
    - Impact on Dhimmi estate power: +50% → +25%
  - ‘Preserve Local Traditions’ 
    - Tolerance of Heathen Beliefs: 1 → 2  
    - Tolerance of the True Faith: \-0.5 (New)  
    - Impact on Dhimmi estate power: +33% → +20%
  - ‘Pact of Umar’ 
    - Impact on Dhimmi estate power: +100% → +50%
- Commoners estate privileges - reduction of impact on estate power to match increased power per pop:  
  - generic:
    - peasants_free_peasantry: +50% → +10%
    - peasants_represented_in_parliament: +50% → +25%
    - peasant_owns_their_food: +20% → +10%
    - peasants_fewer_levies: +33% → +15%
    - peasants_allowed_weapons_privilege: +50% → +25%
    - allow_hunting: +25% → +15%
    - no_labor_sunday: +33% → +15%
    - communal_lands: +20% → +10%
    - partial_yield: +33% → +15%
    - access_to_royal_and_ecclesiastical_courts: +33% → +15%
    - peasants_in_administration: +50% → +25%
    - peasants_autonomous_villages: +50% → +25%
  - unique:
    - invite_german_settlers: +20% → +5%
    - ayuntamientos: +50% → +25%
    - cas_caballeros_villanos: +20% → +10%
- Noble estate privileges - added impact on Commoners and Dhimmi estate power
  - noble_serfdom_rights: added -10% Commoners and Dhimmi estate power
  - manorial_courts: added -25% Commoners and Dhimmi estate power
  - banal_lordship: added -25% Commoners and Dhimmi estate power
- Added negative impact of Noble estate privileges targetting peasants (noble_serfdom_rights, nobles_land_rights, manorial_courts and banal_lordship) on Peasant and Dhimmi satisfaction
- Modify requirements for country rank change
  - prestige requirement changed from 25/50/70 to being positive
  - added requirement about positive stability
  - added requirement about govt. power above 60
- Scaling of lower class estate power moved to free subjects/serfdom slider, with -100% power at full serfdom slider and +50% at full free subjects
- Added impact of sefdom slider on noble estate power with +100% at full sefdom slider
- Scaling of Tribes Estate added to centralization slider, with -50% power at full centralization and +50% at full 
- Changed impact of government reforms on estate power:
  - land_inheritance_act: added +10% impact on commoner estate power
  - universal_serfdom: reduced impact on commoners estate power from -50% to -10% (as effects are moved to actual serfdom value)

##### Disasters

- ‘Decline of empires’ removed, now is ‘Time of struggle’, applies to everyone with more complex logic and less impossible to escape.
- ‘Time of Troubles’ removed, it was bad in vanilla, and needs to be fundamentally redesigned to be reimplemented

##### Warfare

- Land war exhaustion from losses: 100 → 300  
- Fishing boats’ crew is not peasants, but laborers  
- Remove effect of dismantle fort peace option on Theodosian walls
- Tribal levies for non-tribal non-steppe government: 2% → 15%
- Steppe hordes only make steppe cavalry out of tribesmen and nobles of Turkic and Mongolian cultures
- Steppe cavalry levies for steppe hordes: 2% → 50%

##### Setup
- Allow tags on the Indian ocean to see each other for trade.
- Give Indian ocean tags a +250 trade range tech at gamestart to they can reach across the Indian Ocean
- Remove al-hajr and urgench market as they were too small with viable nearby alternatives for its locations

##### Situations

- Fixes to Colombian Exchange situation
  - adapt logic of RGO changing to new mechanics related to demand on goods absent in the market
  - remove prestige cost on changing the RGO
  - modify map mode and tooltips, so previous and new good is visible to a player
  - remove ability to plant Tobacco in Oceanic climate
  
##### GUI
- Added Goods Domestic Product UI in the Economy panel
- Added fIlter button for rgo buildings in building view
- Changed the behaviour of brgo buttons to show rgo buildings 
- Unified goods-panel RGO buttons with the Production view RGO visibility toggle and removed sticky per-good RGO force-show state.
- Reworked the goods-panel Production opener to set RGO visibility through a dedicated scripted GUI based on the selected good, and removed the unused old per-good force-show path.
- Reworked the location window RGO button to open Location Production filtered to the selected location's raw material building path.
- Updated the location window RGO value readout to show current RGO building level versus location-specific maximum level.
- Added a row in the loading screen showing MnT version
- Added M&T logo in the main menu and remove PDX marketing

##### Modding
- Added automated check for correct encodings and line endings via GitHub Actions

##### Climates
- replace all climates with the more varied koppen climates
  - references to older climates point to multiple koppen climates 

##### M&T v0.1.1

### Balance
- Make every level of RGO Building give 1 free building level in its location (so you can't effectively get less available building levels from building up rural resource extraction stuff)
- Similarly for farming villages and tribal transhumant_wool_pasture buildings, give 1 free building level per level as we sort of force the player to have these buildings
- Increased monthly disease resistance reduction for pops to the Bubonic Plague, Influenza and Smallpox

### Fixes
- Fix Fish RGO Building not fulfilling upgrade potential if Location defined as fish RGO
- Fix cost increase per level in RGO modifier (mostly increased cost for mines per level) showing extra cost in green -> make properly red
- Fix possibility of subjects declaring war on Countries experiencing Decline of Empire disaster where they should not be able to declare wars in the first place

### Localizaton
- Localize raw_material_output as Resource Size bonus
- Add rgo_building game concept

##### M&T v0.1.2

### Setup
- Rebalance the distribution of Tribal pops in the world based on historically tribal cultures
  - Split pops between peasants and tribes based on development numbers
  - Ensures somewhat normal distribution of peasants/tribes globally
  - This increases the amount of tribes worldwide (no change to total pop number)

### Military
- Reduce the amount of tribal levies per tribal-population, and make it equal accross the board
- No country restrictions on tribal levies; there's no reason why calling up the more remote people of your lands who for the most part don't really care about your laws should somehow change their composition based on laws or country type
- Remove local_army_attrition from all climates where present. Army attrition blocks reinforcement and reduces morale. These 2 quirks make base attrition in some climates unfun and not feasible, despite being historically realistic. 

### Fixes
- Adds in all the goods transports costs from vanilla, as it defaults to 1. Also added them where it's 1 for clarity.
- Restored some prices to exactly half vanilla price as production chains weren't changed with it.
  - This should fix wool being too cheap and thus used too much to make cloth
- Fix some buildings not buildable in Metropolis due to us forgetting to add Megalopolis = yes line with 1.2 update

### Balance
- Reduce the base power_per_pop for Peasants by 25%
- Disable Peasants power from farming villages
- Disable Settlements in town/city
- Allow wool rgo_building where Vanilla would allow sheep_farms

##### M&T v0.1.3

### decline_of_empire disaster: fix epidemic of suicidal AIs
- Disaster was making AIs insta-declare war, way too often
  - Tune down frequency of this event
  - Give CB to opportunistic neighbor instead of insta declare
  - Add opinion/trust effects
  - Add meaningful ai_chance modifiers

#### M&T v0.1.4

### 1.3.4 Compatibility
- Make mod native to EUV 1.3.4 Pavia
- Estates Pay Building Maintenance system is not fully ready
  - It needs significant updating to be fully restored
  - It works but since building maintenance is now building upkeep efficiency we can't set building maint share to zero %

### Miscellaneous
- Fully comment out the Land good. 
  - It was originally coded because the game did not accept Production Methods without input
  - That is no longer the case so it doesn't fulfil a purpose atm
  - May or may not be reworked into a proper system in the future

### Localization
- Improve localization around centers
  - Added game concepts, removed mentions of specific values in thresholds (not up to date and tough to maintain) 
- Tweaked map mode explanation
- Added clarification to building upkeep efficiency description 
  - To say that in MnT estates pay their proportional share of maintenance costs on shared building
- Fix double blank-space in startup event

##### M&T v0.1.5

### 1.3.6 compatibility
- Buff serfdom societal value: fix fort maintenance reduction and buff RGO size buff
- Update estates file: 
  - Peasant estate satisfaction now helps with Levy Recovery
  - All Estates' opinions of other countries should be more logical
  - Dhimmi will disenfranchise to Nobles
- Update estate privileges files:
  - Allow Noble Villa to be built when Nobles have Land Rights
  - Allow Peasant Hunting Grounds to be built when peasants have hunting permit priv
- Update building files:
  - Buff food capacity of food storage buildings
- Update Goods
  - Wool no longer produces food and has a little bit of base production
  - All classes will now demand some potatoes instead of only lower classes
- Update Location Ranks:
  - Cities and Meglopoleis now grant Mills efficiency and some trade center power (Trade Center power less than Vanilla)
- Trieste Location now starts with Friulian Culture
- Very minor GUI button size update for Trade Advantage
- AI will build max 2 colonial charters at the time (Vanilla change we carry over, unsure why I but I assume they have their reasons)
- Smallpox tweaks, unsure what they do but seems like the disease will be a bit stronger

##### M&T v0.1.6

### Major Estates Pay Building Maintenance update
- Estates pay building maintenance split by estate power; estate-assigned buildings are charged in full to the owning estate.
- Inflation now affects building maintenance through building_upkeep_multiplier instead of building_upkeep_efficiency.
- Vanilla yearly building maintenance increase (years_since_game_start) removed.
- All sources of building_upkeep_efficiency removed and rebalanced.
- Building maintenance tooltip now shows the distribution paid by each estate, with hover breakdowns for shared pool vs estate-specific costs.
- Savegame compatible but requires 3 to 4 months to fully adjust

##### M&T v0.1.7

### 1.3.8 Compatibility - Fully compatible now with 1.3.8 Pavia
- Fix error on refresh of GDP mapmodes
- Update economy GUI file
- Add some cotton modifier to Khambat
- Should fix the Bubonic Plague
- Some minor changes too small to note

### Misc
- Add Modcon loading screen
  - Adds 1 static loading screen
  - Notifying players of the upcoming modcon
  - M&T will have both a presentation and an interview
  - To be removed after modcon

##### M&T v0.1.8

### Amenities
- Added urban amenities building to the game 
  - Adds more building slots (location rank bonuses reduced, but net adds more slots) 
  - Substantially escalating price,
  - Can only build 1 at a time
  - Requirement for upgrading Rank of locations.

### Urban concentration
- Urban Rights from the Boroughs Privileges unlock earlier and double building slots for related industries
- We hope to encourage both players and AI to specialize cities more

##### M&T v0.1.9

### Misc 
- Allow the destruction of markets again (hope this doesn't break anything, but a complete impossibility was never intended)


### Autonomous integration
- Every province, depending on various factors, integrates autonomously.
  - Cabinet action has been removed, parliament issue for integration has been kept
  - Final monthly integration progress is determined by multiplying several factors together:
    - Base: If next to integrated/core (or in a province with 1 seazone difference)
    - Proximity
    - Cultural Opinion
    - Religious Tolerance
    - Global Integration speed modifier
    - Area Integration tech grant a 3x multiplier
  - Integration can be slow but is hardcapped at taking 100 years
  - Capitals are always instantly and fully integrated


##### M&T v0.2.0
### Pavia 1.3 full-release patch
- NOT savegame compatible for those coming from EUV 1.2

### Misc
- Add support_sieges_priority to 'normal' AI military stance
  - Hopefully this helps AIs abandon sieges less
- Reduce market stockpile size to Vanilla level (25) 

##### M&T v0.2.1

### Balance
- RGO price per level increase
  - Mines 50% more expensive per levels instead of 10%
  - Other RGOs 10% per level more expensive
- Lock bribe estate during 1337
  - Income is almost nothing during the first months, so bribing estates is then way too cheap
  - Prevent cheesing players

### Misc
- Limit goods demand from Court and Diplo spending to Location based Countries
  - Was causing too much demand in places with too many BBCs like Japan
- Remove all edits to setup files
  - This should make the mod much more easily compatible with mods altering the setup
  - Make startup building edits via on_startup on_actions instead
- Remove dependency of the court and diplo sliders maintenance events on the existence of France
  - Fire the maintenance in great power score no. 1 tag instead
- Remove M&T edits to Columbian Exchange other than the Climate triggers (as we have Koppen climates)
  - This should prevent weirdness with too much chili Locations in Europe, older M&T versions made tweaks but those haven't been updated in a while
  - Vanilla has fixed most issues with the Situation now, so we are resetting our changes to theirs

  
##### M&T v0.2.2

### 1.3.11 Pavia Vanilla patch compatibility
- Don't carry over free Trade Income for all nations
- Reduce merchant maintenance further to stay at half of Vanilla
- Trade range buffed just like Vanilla


### Balance
- Reduce the amount of cavalry that Tribal Pops can field as levies from 15% of pop to 5% of pop.
  - Tribal infantry from 15% to 10%. 
  - Tribes can still field big armies, but should be less OP now
- Added Rus bog iron advance, giving bonus bog iron building slot and offering a moderately improved iron production for the first and second age (50% more output, equal to bog blast furnace)

##### M&T v0.2.3

### Balance
- Don't allow Estates to upgrade Urban Amenities
- Allow increase control cabinet actions as long as control wasn't perfect in the target province/area. Also always allow the action to continue (so you can have your target be locked at 100% control)

### GUI
- Fix location and economy GUI issues, including zero-level RGO cards, environment icons, indicator alignment, and income graph controls
- Silence income graph helper-variable warnings during startup

##### M&T v0.2.4

### Mechanics
- Cap Court demand of goods at 3x max at 1/3 min depending on court_maintenance efficiency (prevent edge-cases where either almost nothing or a boatload are demanded)
- Broaden the basket for Diplomatic Spending to include more types of goods, but less of them
- Instead of transferring always 50% of Diplomatic spending to Nobles, give their power plus if you have elaborate_court_ceremonies Privilege
- Make sure this transfer does not error if there are no Nobles in a given nation

### Balance
- Allow Beeswax RGO building to be built more broadly
  - Try to combat shortage of Beeswax without buffing output
  - Allow in seemingly reasonable places

### Fixes
- Fix max level for sugar/cotton/tobacco Plantation building being zero globally
- Fix missing keys in RGO buildings max level
- Replace backend check for Milanese and Florentine cloth producing Burgher privs
  - Due to how they were scripted they would often randomly be auto-revoked, this fix prevents that from happening

##### M&T v0.2.5

### Balance
- Increased Levy Cost to a relevant value (75% compared to normal units) compared to vanillas 1%. This is meant to make war actually costly for Feudal nations.
- Remove local_access_to_raw_materials from raised_levies Location modifier, as cost is now handled by making Levies actually cost upkeep
- Reduced AI willingness to join the War of Religions for non-HRE, non-Catholic, and non-Protestant countries, especially Orthodox countries, and added distance from the selected league leader as a negative factor. Truces prevent nations from joining again...
- Don't allow building Amenities in Rural
- Require less Amenities for City (4) and Megalopolis (8)
- Require 200k instead of 400k pops for Megalopolis and no longer restrict to Capital + Market Capital + not a subject
- Nerf bailiffs to only Rural and 20% control

### Fixes
- Fix errors from Dominion subject type

### Misc changes
- Remove modcon loading screen again

##### M&T v0.2.6

### Balance
- Up Amenities required for City (4 -> 5) and Megalopolis (8 -> 11)
- Set important_for_AI flag to Amenities building_type
- Require 20k Burghers for a Location to be valid to become a Megalopolis (in addition to total pop being 200k)
- Make Levies cost only 35% of 'real' cost instead of 75%
  - Was bankrupting too many AIs
  - AI too dumb to not fully mobilize
  - Reduce Tribal Levy cost even more as their goods demand for horses was very harsh on the Tribal nations with poor eco's
- Bailiff tweak:
  - Re-enable Bailiffs for Urban Locations
  - Let them be a source of local Proximity (25) instead of giving maximum Control
  - Building a Local Governor will destroy any Bailiff in the Location (and make Bailiff not buildable)
  - Add this extra info to the in-game description

# Mechanics
- Don't let nations and estates build farming villages
  - There is a scripted system that handles that and should be the only thing handling it

##### M&T v0.2.7

### Great Pestilence reworked
- Imaginary disease Great Pestilence is gone
- Reworked the Great Pestilence Situation:
  - Now tracks Smallpox, Influenza and Measles
  - During the Great Pestilence Situation these diseases can start spawning in the new world
  - First they can only spawn in Locations with top-overlord in the Old World, but everywhere any of the 3 diseases spread will become a valid location for its start
  - Situation-linked events are all reworked to be working off these diseases instead of a 'Great Pestilence' disease
  - Situation mapmode will display with stripes any locations that have already been affected
  - At start 1 smallpox is release on the New World to have something happen for sure
  - Situation otherwise functions pretty much the same

### Fixes
- Fix local RGO size modifier not being applied (we coded global but forgot local D: )

##### M&T v0.2.8

### Faster Universalis integrated
- To be specific, the 24h tick versions, aka, 1 tick = 1 day now
- Ported over performance Defines
- Ported over map market optimizations (actually cache map markers)
- Remove all Societies of Pops at game initialization (as they don't do anything atm)
- NOT (yet) ported: character culling, region removal
- All Credits for these changes should go the authors of Faster Universalis, with a specific mention to Conner, its lead developer

##### M&T v0.2.9

#### Features
- Centers of Importance are shown in the location header, next to the location name and pin, as one tile per category (trade / production / culture / education) tinted by category:
  - a tile displays the center's current tier and is greyed out when the location holds no center of that category, with the tier number (1-4) in the corner
  - the tile tooltip lists the effects the center grants the location, its score and the threshold needed for the next tier, with a progress bar
  - the tier number opens the score breakdown, i.e. every factor feeding that center's score
- The four per-category center map modes become one "Centers of Importance" map mode with its own icon:
  - the colour of a location says which category its most important center belongs to (trade gold, production red, culture violet, education blue) and how full and bright that colour is says how high the center ranks, from a dull local center to a vivid world one
  - stripes mark a location holding a second center, so two kinds of center are visible at once
  - the map mode tooltip lists all four categories - the tier a location holds, its score, the factors behind it and the effects it grants - and, for a category the location holds no center of, the score and the factors behind it that fall short of the local threshold
  - locations without a center keep the default map colour

### Balance
- Disable selling Works of Art to either other Nations or Estates
  - Too exploitative for the player
- Development now directly reduced by looting and sieges.
- Development will now decay at low enough prosperity levels.
- Promotion rules changed, peasants unable to promote to nobles, many other classes able to promote 'upward'.

##### Population
- Entire max population system reworked to be more climate related, and lower in general.
- Population growth does not cease after max population is reached, but instead slowly tapers off with a soft cap.
- Paradox rescaled population promotion speed, causing our own scaling to be too aggressive. 

### Fixes
- Fixed a typo which had made the 'Subtropical Highland' climate give -50% dev growth instead of the intended -5% dev growth.
- Fixed the 'Great Pestilence' situation being visible to 'Old World' nations when they had gotten one of the three diseases during the situation.
- Fixed errors on startup which had caused too many farming villages in locations.
- Fixed morale loss, which failed to scale with the removal of hours.
- Fixed duplicated movement speed in defines, correcting movement speed to M&T values.
- Fixed colonized locations not integrating automatically.
- Every country now receives two months of zeroed building maintenance costs to allow time for the estate building maintenance reductions to kick in. This should prevent most day 1 bankruptcies.
- Foreign buildings now properly have their maintenance accounted for when distributing building maintenance to estates. This should prevent building based countries from collapsing.
- Building maintenance reductions for AI countries should now be applied properly instead of them being double charged.
- Fix the production center score erroring out when a location has no urban goods value yet (that value is only written by the yearly pass), which blanked the score in tooltips and spammed script errors
- Remove non-working performance Defines for now (they were in the wrong folder so didn't do anything)

##### 0.2.9.1

### Hotfix
- Reduce global upkeep cost of Levies from 35% to 20%
- Reduce Tribal Levies goods upkeep cost on top of that

##### 0.2.10

### 1.4 Rio Salado Compatibility
- Make the mod work
- Add Camels RGO building and everything it needs
- Remove navy_demands file; Vanilla upped demands for goods even more than we did making our changes obsolete
- Remove Faster Universalis hourly tick removal files, since Vanilla implemented this, we will use Vanilla way
- Vanilla removed Marry Noble interaction, we do not

### Optimization
- Use every_ownable_location instead of every_location_in_the_world for calculating Centers of X. Should be significantly faster

### Features
- Add a specific Price Type for Urban Amenities
- Split RGO upgrade costs to all the Vanilla types of expand RGO cost, so no longer farming cost modifier for all of them
- Add a clause to make integration speed faster when connected via a lake

### Balance
- Child eduction balancing
  - 3 tiers of goods stat traits
  - 2 tiers of bad
  - 4 mixed stats pretty good trais (less rare)
  - 1 (Rowdy) trait that is the best for mil but reduces education effect slightly
- Disable Navy Upkeep doubling (exponentially) every age; might need some increase in goods later but Vanilla thing was bonkers
- Add food output to RGO-Buildings for Camels, Horses and Wool as a modifier, so that their operation makes food but that the food isn't traded together with the goods
- Rebalanced trade distance cost by reducing trade range from tech and modifying distance calculations. Also results in more believable trade routes. (But for crossing unexplored teritory)

### Fixes
- Fix Levy Scales (reduced Levy Sizes by 25%) not working
- Fix Ottomans special reform instantly becoming invalid

##### 0.2.11

#### 1.4 GUI compatibility
- Center the compact RGO card within the location infrastructure row.
- Place the four location center indicators in larger horizontal pairs beside the owner flag below the location name.
- Show RGO buildings by default in the production table while preserving explicit visibility choices.
- Migrate the M&T interface to EU5 1.4, restoring economy and map-marker panels while preserving building-based RGO management, production filters, historical graphs, center icons, and estate maintenance breakdowns.
- Remove obsolete FUM speed controls and redundant marker definitions; retain the precomposed marker and pie-chart visuals.

### Balance
- Tribal Camelry balancing:
  - Make sure that Tribal Camelry Levies are the same size as Tribal Cavelry (which we reduced vs Vanilla)
  - Make Tribal Camelry Levies only recruitable in Provinces which produce Camels, not entire Markets
  - Fix the camel recruitment province scope check to prevent repeated script errors.

##### 0.2.12

### Ongoing Camel Unit balancing: 
- Replace Climate checks for movement speed/combat with vegetation checks
  - Camels are for now 50% faster in Desert (Vanilla 75% move cost reduction seems absurdly much)
  - 25% faster in Sparse vegetation (aka steppes)
  - 25% slower in Jungle and 15% slower in Forest
  - Combat boni: 15% in Desert and 10% in Sparse
- For now left Camels (both Regulars and Levies) to be only recruitable in Provinces that produce them
  - This should prevent full camel armies, and help give the player a sense of 'my camel units come from place x where they breed camels'

### Fixes
- Add missing auto_modifier sea_land_transition_cost_distance_from_capital
  - This missing caused proximity from capital land -> sea cost to be virtually free
  - Make value 25 instead of Vanilla's 35 (in M&T you get more proximity but its effects are less strong)
- Fix the "Legacy of Osman" special Gov Reform still being available after the end of the Rise of the Ottomans Situation
  - Lock it requiring: 
    - Be country TUR (the Ottomans) AND:
    - Current date is either before 1350 (the last possible start of the Situation) or the Situation is ongoing

### Balance
- Remove the 25% global lumber output modifier on paper_guild_cloth_maintenance_advance (Banking tech in Age of Renaissance)
  - Our data indicates that there was just an oversupply of lumber worldwide in the game
- Tune down the modifiers of "Legacy of Osman" a bit as they were stupidly overpowered
- Buff Sand production output
  - Quartz sand RGO building: 1 -> 1.25
  - Bad Sand pit building: 0.6 -> 0.9
- Add new improved RGO-building production-methods for tea, coffee, cocoa, alum, horses, camels and sand
  - Mostly to combat lategame shortages as identified from observer games
  - We tried to tie it to real historical technological improvements

##### 0.2.13

### Fixes
- Add missing stab cost efficiency malus to new subject types
- halved AI/trade order minimum trade profit to match halved goods prices.
- Remove the wartime commander requirement from Legacy of Osman.
- Taper AI food construction weight smoothly as surplus rises relative to consumption, and apply the scaled starvation penalty as a province modifier on the monthly update.

### Balance
- Further rebalanced trade routes to actually cost more at long distances. And shifted age 4 trade maintanance bonus to be less overpowering.
- Subsistence agriculture output: 0.8 → 1.1. Double the food production bonuses from five agricultural advances.
- Add 27 researched production methods for food RGO buildings.
- Increase AI construction priority for food RGO buildings and Irrigation in provinces with low food surpluses. AI Irrigation requires at least 40 local food production.
- Scale the population growth and life expectancy penalties from starvation with the estimated local food shortfall.
- Add basic PM for most RGO buildings and make sure there is an input for those generating 1 unit.

### Features
- Split Transhumant Wool Pasture into tribal livelihood buildings with different production methods based on local climate and terrain.

##### 0.2.14

### Compatibility
- 1.4.9 compatibility
- Fixed urban rights impact on marketplace caps

### Fixes
- Add missing climate icons and frames (tinted frame with the corresponding koppen color code
  and gave a frame background for topography)
- AI will now consider producing a good in a rural location even if it can be built in a urban location in the same province instead
- Centers of Importance: fixed regional promotion at exactly the threshold and the world tier modifier duration, moved the culture centre country effects to a scaled auto modifier, and rescaled production centre efficiency to vanilla constants.

### Balance
- Increase bog iron smelter output by 40%, lower the iron mine per-level expansion surcharge from 50% to 10%, and split Iron Mines into an input-free baseline method (1 Iron) plus a second method using Tools and Coal/Lumber (bringing totals to 1.7 / 2.26 / 3.1 Iron).
- Remove the tools requirement from Logging Camp construction.
- Logging Camps produce 0.75 Lumber without upkeep goods. The Mills advance unlocks Timber Works, which produce 1.125 Lumber without inputs. A second production method brings total output to 1.75 with Tools or 2.25 with Tools and draft animals.

#### AI
- AI gold importance now tracks each country's finances. Countries with a low income or a small treasury value gold more, save, and favor buildings that pay back well. Rich countries value gold less and spend on infrastructure such as bridges, libraries and universities. Income and treasury are measured against the world average tax base, scaled to the country's size.
- The AI builds more iron, coal and lumber production and more tools production, which were short across the world and held back construction.
- The AI now compares building costs to 10 years of tax base instead of 1, so it no longer rejects buildings as too expensive eeven when it has the money to build them.
- The AI builds production for missing goods inputs at a minimum of 5% profit instead of 20%.

##### 0.2.15

### Fixes
- Fixed duplicate Lumber RGO button on the location Infrastructure tab when a location has both a Logging Camp and Timber Works.
- Fix Vanilla behavior where upon the annexation of the Leader Country of a Patriarchate a random nation is chosen -> chose the nation with the most Great Power Score instead

### Balance
- Nerf lumber output of the Timberworks (Lvl 2 Lumber RGO building) by roughly 30% and nerf iron output by roughly 20% (earlier buffs were a bit much)
- Consolidate Fiber Crops Farm and Fiber RGO building into a unified building. Add a temporary script to clean up savefiles (and assure this does not break compatibility)
- Add a free building level per building for remaining rural buildings that didn't have this yet (cities get full, the countryside doesn't)

### Backend changes
- Use REPLACE_OR_CREATE for both pop_types and goods, to make our mod more easily compatible with other mods
  
##### 0.3.0
- Major feature patch focussed on systems, mainly a Food/Farming rework, the addition of Local Wealth Pools and a Banking/Credit system rework.

### Food/Farming rework
- New good: Provisions introduced. Provisions are the only source of food.
- All food goods must now be converted to provisions before being consumed
- The "monthly food", "monthly food modifier", and "monthly food multiplier" modifiers have been removed
- Fixed the GUI to align with the food consolidation
- Now farm based RGOs use peasants as their workforce, while other RGOs use laborers.
- Wheat renamed to Staple Crops
- Removed Rice, Maize, Potatoes, Sturdy Grain and replaced their placements with Staple Crops
- Added new building tiers to all edible crops and many other RGO buildings
- Subsistence output raised to 2.2 food
- Subsistence farmers also produce Provisions from Common Goods
- Food Consumption split between luxury goods demands and Green Apple Food consumption.
  - Pop Type: Green Apple + Pop Demands (vanilla food consumption)
  - Nobles: 4 + 6 = 10 (vanilla 20)
  - Burghers: 3 + 3 = 6 (vanilla 4)
  - Clergy: 3.5 + 0.5 = 4 (vanilla 5)
  - Soldiers: 3 + 1 = 4 (vanilla 5)
  - Laborers: 2.5 + 0 = 2.5 (vanilla 1)
  - Peasants: 2 + 0 = 2 (vanilla 1)
  - Slaves: 2 + 0 = 2 (vanilla 1)
  - Tribesmen: 0 (vanilla 0)
- Pop Food Consumption is now tracked as provisions demand in the market
- Population Capacity now lowers Pop Growth for each Pop Type as it approaches full capacity and will no longer cause deaths
- Closed and Partially employed buildings will no longer continue demanding pops to work them
- Starvation impact on pop loss is now dynamic. Starvation will cause pops to demote more aggressively as long as it lasts.
- RGO Max Levels have been reworked and now include base levels for each extraction and good type, as well as modifiers for each of these
- All RGO buildings have had their production methods reviewed and consolidated into two primary parallel slots, Basic extraction, which requires no inputs, and advanced extraction which requires large inputs.
- Food RGO buildings have on-site provisions production, converting some of their output directly into provisions from the same building.

### Wealth Pools

- All Locations now track their Gross Output (the total value of what they produce), a cut of which will go as Wages to each Location's Local Wealth each month
  - Wages lower Production Efficiency at the same rate to pay for the wealth transfer
  - High wages will increase local migration attraction
  - Local Estates split the wealth from wages in proportion to their local power, and wealth shares slowly drift towards this power share.
  - Wages are affected by Location Rank, Development, Prosperity, Urban Rights, percent of pops as Laborers/Peasants/Slaves/Tribesmen, Privileges, Government Reforms and some SVs. 
- The player or ai may directly invest in the local wealth of their locations. It will be split by local estate power share
  - The pope may take a diplomatic action to invest directly into the wealth of clergy estates in locations with a cardinal or cathedral, gaining relations with the location owner and applying reformation resistance to the location.
  - National Estates will, based on their financial situation, either Invest wealth in Locations or Seize it from them.
  - Local Wealth is invested automatically every month per estate per location, building up Investment Levels, which provide scaling modifiers in theme with their estate. Investment levels require sustained influx of wealth, and if not maintained they can decay
  - Local Estate Building maintenance is paid for by Local Wealth
- Each Estate in each Location can construct Buildings using their Local Wealth
  - They can also build RGO-buildings if the Country has the modifier that allows that Estate to build RGOs. 
  - Estates try to build intelligently, factoring in profit, missing input Goods, output good price relative to base, food availability, urban rights, available workers and currently existing levels. 
  - This system has no country-wide limits and does not interfere with the Vanilla system of National Estates constructing Buildings. 
- New Looting Mechanic that can steal/destroy Buildings, Investments
  - Army size is compared against Location Size to scale the effects of Looting
  - Population can be killed, devastation applied and War Exhaustion will then be added to the owner in tandem with Antagonism for the Looter. 
  - Buildings destroyed by looting don't just disappear but are turned into Rubble, which gives some negative modifiers and needs to be cleared (by 'upgrading'), Estates will also help clearing Rubble
  - Looting is scaled by Looting Intensity, which is a combination of a Nations looting Stance (Restrained, Moderate or Ruthless) and the Armies Indiscipline
  - Army Indiscipline will lower the morale of an army after it loots the location.
  - Wealth gained from looting is divided between Country and Estates based on Power Share distribution and is gained immediately after occupying a Location
  - An event at the end of each war will show an overview of the destruction your armies caused. 
### Credit
A full monetary and financial layer built around Credit (a new Good), Banks (BBCs), Companies, Colonies and a Stock Market.  

- Adds Credit as a tradeable market good produced by banks and consumed by loans and financed buildings/production methods
  - Many buildings can use Credit-augmented PMs, unlocked through Advances
- Interest rates for each Country rise and fall based on local Credit supply/demand and a country's debt relative to income.
  - Advances that used to give less interest on your loans now give credit output bonuses instead.
  - Banks will offer Loans to nations at war and chose to do so strategically
  - Add an interest-rate history chart in the Borrow tooltip 
- Banking countries autonomously open, upgrade, or close foreign branches, negotiate charters, offer loans, refinance debt, buy debt on the secondary market, merge/buy out rivals, and spawn dynamically
  - When a country goes bankrupt, banks that lent to it suffer either a liquidity crunch or a full bank-run crisis.
  - Banking Countries and Trade Companies can offer shares on a live Stock Market
  - These shares can then be traded, dividends can be doled out
  - Companies can either go bankrupt or nationalized by the host nation, rise due to big profits and even stock market bubbles can occur
  - Holdings of these companies can be impacted by the Looting mechanics
  - Nations can become a Bank's Patron, after which the banks will lower rates for them and raise interest rates for their enemies and rivals in offer for protection. In case a Bank join a Patron in a war they are able to raise mercenaries to assist in the fighting. 
  - BBCs that are struggling financially can be bought out/merged by other BBCs and fully annexed if all of their shares have been bought.
  - BBCs can, after Global Trade, target even profitable other BBCs for a hostile takeover

### Balance
- Adjusted red turban situation integration action, ensuring China has some possibility of unifying.
- Major balancing done in regards to goods production/demand via Buildings, PMs and technologies
- Towns, Cities and Megapoleis now reduce Max Local Control (-2.5, -5 and -10 respectively)
- Great Pestilence tweaked (aka made more deadly)
- Each Location's size in KM^2 is now taken into account for their proximity cost over land (divided into 10 tiers)
- Local governors now give only 35 proximity, but there is no limit on their amount
  - The Itinerant Court Seat now gives 70 proximity, up from 40
  - The state directly pays full buildings maintenance for the governors though

### Quality of Life
- Added background coloring for Construction map markers in the color of the Estate who is building them (Purple for the Nation)
- Introduce a Nation Dashboard showing different plots, stats, and tables regarding your nation. It features 4 sections: Macroeconomics, Microeconomics, Production, and Consumption.
- UI adjustments to make seeing which PMs are being used by buildings easier at a glance.
- UI adjustments in the balance tabs, e.g. updated graphs and a breakdown of what types of buildings you are paying maintenance for.

##### 0.3.1

### Balance

#### Warfare and Conquest
- Buff assaulting forts so that its actually somewhat viable sometimes instead of just being press button to delete your army
- War score efficiency grows with the average tax base per location in the world so late game conquest scaling is more reasonable.
  - Conquered land now adds +25% separatism instead of +50%
  - Increase settler pull from newly conquered land has been removed
  - Looting wealth causes five times the antagonism and twice the amount of war exhaustion
- Restore Kingdom of Lombardy Cabinet Action for Milan nerfed to be less OP within our Autonomous Integration system
  - From 1.5 montly integration to 0.5

#### Armies and Levies
- Make fishing boat naval levies more common
  - Allow peasants to crew them too, not just laborers and take peasants into account too for calculating size of the levy
  - Allow to build in coastal locations that have at least one level of the fish RGO building (any of its 3 tiers) or Pearls RGO-building or fishing village 
  - Increase amount of boats but decrease number of dudes it can transport to 100 (to make it truly worse than cog)
  - Change intended to help mainly small coastal nations be able to transport troops over sea without needing a professional navy
- Making bribing mercs cost more than hiring them
  - In Vanilla bribing mercs cost 0.6x base unit price because logic, cheaper than origanally hiring them which is 0.8x
  - Make this cost 1.6x to be twice as much for bribing to your side than its original hirer paid
- All land levies, tribal levies excluded, have had their base levy size doubled to account for our lower expected control ceilings
- Land Unit maintenance costs synced with their goods demands. This brings Infantry back up to a reasonable cost compared with other unit types.
  - Recruitment goods demand for all land units has been scaled to 1.5x their maintenance demand.
  - Infantry use more weaponry, leather, cloth and tools. A regular infantry regiment goes from about 0.15 weaponry and 0.1 leather to 0.8 weaponry, 0.55 leather, 0.7 cloth and 0.2 tools. 

#### Currency
- Nerf base inflation from -0.2% back to Vanilla's -0.1%
  - Aka nerf minting a lot, try to stop too much influx of money into the economic loop
- Added fur as a currency type, with one as pure fur and one as fur and silver, for countries with limited access to silver, gold, and copper
  - Russian language (including Novgorodian dialect) culture countries now use fur as currency by default, and the mint the denga event as Muscow now allows you to change to a mix of silver and fur as currency
  - Swedish copper coins minting option now nerfed to normal minting levels instead of being randomly 2x better

#### Population
- Population capacity has been reworked globally, base size now comes from location size and from the Polders building. Climate, Topography, River Modifiers, and modifiers on RGOs then multiply to increase or decrease it. Development and Vegetation act as final multipliers. 5 advances have been given +25% population capacity modifiers to help global populations scale historically. Current goals target 1 Billion pops globally by 1837.
  - The Nile Delta modifiers grant +200% local population capacity as the region is an outlier by all other existing metrics.
  - Each point of development gives +0.0025 migration attraction, and +3% final population capacity instead of +2.5% local population capacity
  - Population density now causes pops to migrate away twice as quickly
  - Accelerated impacts of overpopulation gives -0.25 migration attraction instead of -25, and no longer has its own +50% migration speed modifier
  - Population no longer lowers migration attraction
  - Building levels now grant small migration attraction increases
  - The collective intention here is that urban locations will offeset any penalties to migration attraction with building density and will eventually exxceed their population capacities. Less attractive rural locations will have their pops migrate out into cities and will sustain the majority of pop growth.
- The Egyptian Plague gets weaker over time. Its death rate falls to a tenth of its starting rate between 1350 and 1500, so Egypt can slowly recover

#### Food
- Pop food demands re-adjusted. Provisions are now paid for by the pops that consume them from local wealth.
  | Pop type  | Food before | Food now | Luxury food before | Luxury food now |
  |-----------|:------------|---------:|:-------------------|----------------:|
  | Nobles    |           4 |        4 |                  6 |               6 |
  | Clergy    |         3.5 |        3 |                0.5 |               2 |
  | Burghers  |           3 |      2.5 |                  3 |               3 |
  | Soldiers  |           3 |      1.5 |                  1 |               1 |
  | Laborers  |         2.5 |     1.25 |                  0 |               0 |
  | Peasants  |           2 |        1 |                  0 |               0 |
  | Slaves    |           2 |        1 |                  0 |               0 |
  | Tribesmen |           0 |        0 |                  0 |               0 |
  - Subsistence workers are exempted from paying for their provisions demands. Excess provisions, as well as 'common goods' added as a new direct income stream to local wealth.
  - Wages are no longer paid for subsistence output
  - Market food price lowered back to 0.05. Due to this not being removable, this cost is simply abstracted as the cost of moving food to a province within the market. Food purchase cost discount removed.
- Provinces keep up to 95% of their food stockpile capacity, up from 75%, and sell the rest to the market plus their surplus each month. The market no longer refills provinces above that. This ends a vanilla loop where provinces sold food one month and bought it back the next, causing massive fluctuations in income

#### Markets and Trade
- Market stockpile size is now dynamic and follows 1/10th of market food stockpile size. Existing market stockpile modifiers have been raised.
  - Goods stockpiles now add 1% of the goods they hold as additional supply, available only for trade, in the market.
  - Additional supply from goods stockpiles now affects goods prices.
- Base trade range modifiers reverted to vanilla values. This means a lower base trade distance and larger relative increases over time. Trade capacity costs now grow half as fast with route distance past the trade range
  - Each generic light ship advance now gives +10% sea trade efficiency, and each generic supply cart advance now gives +10% land trade efficiency
  - Merchants' Quarters now give +2 trade advantage, trade capacity and burgher trade capacity, up from +1.5, and Grand Marketplaces give +3, up from +2
- Market/Staple Town Rights tweaks:
  - No longer gives double the amount of intended marketplace levels
  - Harbor capacity -> trade embark/disembark efficiency (for the staple rights)
  - Market access -> local trade capacity modifier (for the market rights)
  - All give some local burgher power

#### Buildings and RGOs
- RGO tiers are now more expensive with each upgrade. Cost per level scaling has been removed due to AI being unable to understand it.
  - Farming: 200 | 400 | 600
  - Mining: 500 | 1,000 | 1,500 | 2,000
  - Hunting: 300 | 600 | 900
  - Gathering: 300 | 600 | 900 | 1,200
  - Logging: 200 | 400 | 600 | 800
- Building costs raised and level scaling removed other than urban amenities. New costs per age: 250 | 250 | 500 | 1000 | 1500 | 2000
- Buildings no longer get production efficiency from their level count. Instead each level of a building raises the output of its main good in the location by 0.5%, in addition to reducing overall output as a anti-snowballing measure, this makes upgraded buildings viable immediately after construction.
- The RGO of a location's own raw material gets +0.5 Ideal RGO Size
  - Development raises RGO size a fifth as much as before, copper no longer gets a unique bonus from it
  - Farming RGO size from irrigation reduced from 0.15 to 0.05
- Irrigation can be built in any location on a river or next to a lake, by players and the AI alike. It no longer needs a food RGO or RGO level 3
- Clearing rubble is now free and takes 120 days. Each cleared level sells 20 masonry, 10 lumber and 10 stone to the local market, and the money from the sale goes to local wealth. Team discussions poointed towards rubble being something that historically helped with construction by providing already refined materials.
  - Rubble no longer employs laborers or has a stone producing production method.
  - Estates can always clear rubble, even with no wealth or while in debt in the location
- Caravan stop now requires camels instead of horses to build and its trade capacity got a nerf (1 -> 0.8)
- Requirements for Locations to be able to build Horse RGO-buildings loosened
  - Hills and Plateau topography Locations are now eligible
  - Cold Steppe and Hot Steppe Climates are now eligible

#### Government and Estates
- Reduce T1 Local Governor and Lieutenancy upkeep cost
- Guilds, workshops and manufactorys, and their company versions, now give +5% local burghers power per level
- Banks now give +50% local burghers power
- Local markets and artisan guilds now give +50% local burghers power
- Noble courts no longer lower max control
- Noble investment lowers max control by 1% instead of 1.5%
- Tribal buildings no longer lower tribal promotion by 5% per level. The percentage of Tribesmen in a location now provide a scaling -100% Tribesmen to Peasants promotion modifier 
- Each 1% of estate satisfaction above or below 50% now moves the satisfaction of its pops by 1%, instead of 2%
- Estates are now less likely to build a new type of building when there are already many different building types in a location.
  - Estates no longer have a national limit on how much gold they move into their locations each month
- A neglected estate lowers pop demand by 10% instead of 5% per level
  - Neglected peasants lower the growth of peasants, laborers and soldiers by 5% instead of 0.05%
- The wage rate now raises local pop demand by 5% per wage percent
- Estates can now reclaim poorly performing production buildings, estate buildings that are pushing them too far into neglect
  - Estates take down the estate buildings of an estate that has no power in the location, one level per turn, and keep the refund

#### Religion and Disasters
- Muslim countries can now import wine, beer and liquor
- Muslim pop demand for wine, beer, and liquor set to 0
- Decline of Empire nowat -50 stability or lower, instead of below 0. AI empires are far better at consolidating and less likely to fracture without good reason.

### Fixes
- Add fruit and olive output malus to raised_levies modifier
- A company can now buy out a building at its max level
- Setup issues with the locations of Barletta, Famagusta and Mechelen resolved
- The gross output tooltip of the location window now lists local goods again
- The economy dashboard was corrected to account for changes with how subsistence agriculture is valued by local wealth.

### Diplomacy
- AI Conquer desire now affects the decision to accept or maintain an alliance 4x more strongly
  - AI Conquer desire now counts affects alliance decisions any opinion, not only below 150 opinion
  - Great powers consider their Conquer Desires 4x more strongly when making alliances, regional powers 2x, and hegemons 10x
- New alliance decline reason "Their Enemies Would Become Ours": a country is less willing to ally or stay allied with a nation whose rivals and threats are new and dangerous.
  - New alliance decline reason "Allied to Their Enemy": -30 when a country is already allied to a rival or threat of the other
- An alliance with a country that has a larger economy costs more diplomatic capacity. The economy factor has been increased from 2 to 4, and its cap from 3 to 6

### AI
- AI personality now matters more for how often the AI plans wars. Every 10% of aggressiveness now changes the chance to plan a war by 10%, instead of by 1%
  - All personalities except for Isolationists now have some percent chance to declare war. Previously nearly 50% of AI nations never even considered declaring war.
- AI great powers and regional powers now annex their vassals more aggressively and stop releasing new ones
- AI gold importance now compares a country's treasury to its own tax base, not to a world average. A country in debt or with a small treasury values gold more
  - Small countries now need a baseline amount of saved gold, so they no longer feel rich and waste their money before being able to consider buildings.

#### Performance
- Due to a variety of optimizations, Obsever games in 1837 are now running 25% faster than v0.3.0. Around 20 seconds faster per year.

### Features

#### Markets and Provisions
- Market Stockpile Capacity now scales with Market Food Stockpile Capacity at 10% the size.
- Stockpiles now add 1% of their stockpile to the market as available trade supply.
- Supply from stockpiles now affects goods prices.
- New good: Packaged Provisions, which lets prepared food be traded between markets.
- Three buildings now handle provisions. They replace the windmill, fishmonger, butcher, game warden and produce market
  - Provisions Market: turns food goods into provisions
  - Provisions Export Market: turns food goods and packaging into packaged provisions
  - Provisions Import Market: turns packaged provisions into provisions
  - The three provisions buildings share one max level. Local food consumption, food RGOs and some advances give max levels
  - All 3 provisions buildings can be converted into one another at no cost by hovering the building and selecting the target market type in the tooltip

#### Buildings and Estates
- Company buildings now share a max level with the domestic building they imitate so both compete for the same capacity.
- Estates now reclaim buildings in locations when they are performing poorly or their employees could be better utilized. The estate that reclaims them will regain 50% of the current construction cost.
  - While less than 3/4 of the local population is employed, builldings can be reclaimed if the workers would be more productive as subsistence farmers
  - Estate Buildings may be reclaimed by their estate if the owning estate is at 2 or more levels of neglect and losing money.
  - Estate Buildings owned by estates with no pops in the location can be reclaimed by other local estates
  - If more than 3/4 of the population is employed, a building can be reclaimed if the pops employed are being less than 25% as productive as other pops of their pop type.
  - Food production cannot be reclaimed if the province is short on food
  - Special buildings, trade buildings, forts, unique buildings, government buildings, and other maintenance costing buildings cannot be reclaimed.

### Quality of Life
- The building tooltip has a lock button that keeps the production methods as the player set them
- Production method slots with many methods wrap to a new row
- The location population tooltip lists its population capacity modifiers in a compressed format with details on hover.

##### 0.3.2

### Balance

#### Proximity and Governors
- Proximity reworked to be more forgiving in similar terrains and harsher at transitions.
  - Moving between different topographies now changes proximity cost scaled by the difficulty in making the transition. Flatland to Mountains applies more of a penalty than Mountains to Mountains. This is in addition to the baseline effect of the topography on proximity efficiency.
  - Final proximity costs of traversing via roads and rivers generally reduced. No Infrastructure 30 → 30, Gravel road 26 → 22, paved road 23 → 18, modern road 16 → 14, railroad 8 → 10. River 23 → 18 upstream, the same as a paved road, and 19 → 14 downstream, the same as a modern road
  - Gravel roads cost 20 gold per distance, up from 8, and paved roads 40, up from 25
- The Itinerant Court Seat gives 70 proximity, up from 40, to improve Castile's performance.
- The Bailiff is disabled, and existing ones are removed as it had no clear role with new buildings introduced.

#### Warfare
- Antagonism from looting decays by 5 a year, up from 2

#### Food and Wages
- New Local Wealth feature: Ration Wages. Instead of driving the entire world into permanent Neglect, wages will now rise to cover provisions expenses. These Ration Wages do not provide the same pop demand and migration attraction benefits as the Wage Rate, which has been renamed to Standard Wages.
- Neglect no longer lowers the Standard Wage
- Subsistence agriculture output reduced from 1.2 → 1.1
- The four villages now make 1.1 provisions directly instead of making a food good then turning it into provisions.
- All soldier-worked maintenance buildings now pay for their workers' provisions as building upkeep.

#### Slavery
- Slave rework. One Slaves good is now a month of work by 1,000 slaves and is consistently sized across all production methods.
  - RGOs now have a slave labor production method slot. These methods take the Slaves good as an input, scaled to 1/4 the size of the employees working the building, and produce the same amount of output as the best basic extraction method currently unlocked. 
  - New Slave Quarters buildings employ 1,000 slaves per level and produce 1.0 Slaves good with provisions as an input. They are the only source of the Slaves good
  - Towns with slaves in 1337 start with 1 to 5 levels of Slave Quarters. All other slaves still become peasants at game start
  - Slave Markets and Slave Centers now only enslave people and no longer make the Slaves good
  - A new Rural Slave Market building has been added for rural settlements which produces a quarter of the enslavement for half the upkeep. It employs 25 Burghers.
  - Slave Markets, Slave Quarters and slave labor in RGOs need the modifier "Slaves working with Raw Materials" (Muslim, folk and tonal religions, and colonial nations). Other countries can build the markets and quarters overseas only
  - Slave Centers are no longer blocked from locations whose dominant religion is the builder's
  - Slave Centers are now removed when there is no one left to enslave and no slaves are left
  - Burghers reclaim Slave Markets in locations with no one left to enslave
  - The Slaves good has a base price of 0.5, down from 1.5, and a transport cost of 0.25, down from 1. Both are intended to maintain its viability as a trade good and input good.
  - Plantations use 0.083 Slaves per level, down from 0.25, and also require enough provisions as input to feed them.
  - Slave barracks use 0.083 Slaves for every 1,000 slaves they employ and also require enough provisions as input to feed them. Mamluk and Saqaliba Barracks employ 1,000 slaves, down from 2,000. Ghilman Barracks give 64 monthly manpower, up from 52, and Saqaliba Barracks 22, up from 10
  - Trading 1 unit of Slaves moves 83 slaves a month, down from 200. It's intended that it takes 1 year of trading 1 Slaves good to move 1,000 Slave pops.

#### Buildings and Trade
- The Windmill is back, its vanilla function is restored with +20% wheat output instead of +10% and can be built wherever wheat can be grown.
- Fiber crops, chili and silk farms get a second tier for their RGO: Retting Ponds (New World Crops), Chili Seedbeds (the same Age of Reformation tech as coffee, cocoa and tea) and Mulberry Groves (Silk Guild tech, which also gives 25% more silk farm levels). Like the other second tiers they make 1.5 per level instead of 1 with fewer workers
- Settlements give +1% yearly population growth again, and their upkeep can now use stone, masonry, or lumber instead of stone and lumber
- Estate buildings now cost about 1 gold a month per level in upkeep goods, up from 0.06 to 0.53. The few that already cost more are unchanged
- Estates can no longer build Village Granaries, maybe they'll find a new obsession
- Trade weight of packaged provisions lowered from 1 to 0.25, and of wheat and legumes from 1 to 0.75
- Ternate, Tidore and Amassing get +10 cloves RGO size
- (Royal) Staple Rights (Trade harbor town rights) buffed: gives harbor_suitability again instead of trade embark/disembark speed and now also gives a bit of Local Trade Capacity

#### Centers of Importance
- With all the new features our Centers of Importance needed a face lift as something to strive towards. Formatted as Local | Regional | Continental | World
  - Trade: +5 | +10 | +25 | +50 trade capacity and trade advantage, instead of burgher trade capacity
  - Production: +2.5% | +5% | +10% | +20% production efficiency, up from 1% | 2.5% | 5% | 10%
  - Culture: now also give
    - +1 | +2.5 | +5 | +10 pop assimilation speed
    - +1 | +2.5 | +5 | +10 pop conversion speed
    - +0.1 | +0.25 | +0.5 | +1 migration attraction
  - Education: now also give
    - +10% | +25% | +50% | +100% institution growth
    - +10% | +25% | +50% | +100% monthly development growth

#### Government
- The Agricultural Cultivation reform now also moves the country towards Traditionalist by 0.2 a month
- The Milan event "A United Realm" needs 10% less average control: 50% at 0 stability and 40% at 100, down from 60% and 50%
  - Milan can revoke the Visconti City States privilege at 40% average control, down from 50%
- Buff Innovativeness and Capital Economy Societal Values
  - Capital Economy max Production Effiency bonus from 10% to 25%
  - Innovativeness now grants up to 0.15 monthly base Research Speed

#### Institutions
- Increase distance divisor for institution trade spread to allow institutions to spread from trade again.

### Diplomacy
- AI great powers and regional powers now seek out smaller countries that border their rivals, improve relations with them and guarantee them. Opinion matters more when deciding who to offer guarantees to, up to +25
  - The AI will not guarantee a country whose land it wants
- Each guarantee offered raises the diplomatic capacity cost by 0.2 for all existing guarantees. AI are less likely to offer guarantees the more they have.
- Regional powers can no longer be guaranteed, like great powers. Rising to great power status will turn an existing guarantee into an alliance.

### AI (With some influence from Xorme for warfare behavior changes)
- AI countries can now start wars against their neighbors while they are already at war if they don't have levies raised, and wait less between wars. Aggressive countries fight up to 3 wars at once, defensive ones fight 1, and isolationists never start multi-front wars. They take into account potential coalitions but will use no-CB wars if their antagonism is low and stability is high.
- AI armies and fleets attack with a smaller advantage, chase enemies for longer, and rely more on regulars than on levies
- AI countries hold out for bigger peace deals in the first 3 years of a war and tire of war later
- AI countries in debt or saving money pay more to try to get out of stability deficits
- AI countries now also choose production buildings by the total profit they would make rather than only considering government profit
- AI countries running larger deficits value gold more
- AI countries place governors better: they now predict how far a new governor would reach with the game's own proximity calculation

### Fixes
- AI countries build rural buildings again in provinces with a town (All I want for Christmas is this bug to be fixed)
- AI countries are no longer blocked from converting provisions buildings to export or import markets if they have less than 250 gold
- The economy window shows Farming and Extraction output again
- Estates can no longer plan more buildings than their local construction limit allows
- Fix the same Locations being able to spawn Fishing Boat Levies and other Naval Transport Levies at the same time
  - When 2 levy types were available the engine would have a seizure and get rid of one of the two. 
  - This fix should increase the amount of total naval levies whilst raising a mixed levied navy
  - Credits to user Rafnir for finding this issue

### Quality of Life
- Buildings that the Crown pays a salary for now show it as a Crown Salary modifier
- New map modes: Ration Wage Rate, and Local Wages for both together. The old Wage Rate map mode is now Standard Wage Rate
- Building lists show five or six production methods three to a line, so the icons no longer spill out of the row
- Calculations in tooltips use real multiply and divide signs

## 0.3.3

### Fixes

#### Advances
- Make Improved Storehouses Age 4 mil focus Advance give global_food_capacity_modifier  instead of obsolete "Local Access to Raw Materials"
  - Also make some basic edits to its description so that it refers to the new modifier

#### Economy
- Foreign companies and banks now need a charter (or an overlord/subject relationship) to construct buildings in another country
  - State banks can now also request charters to build abroad
- Added cooldowns and limits on charter requests from AI companies and banks to avoid spamming the player
- Add missing local_burghers_desired_pop modifier to Iron Foundry (tier 3 Tools building)

#### Government
- Restore Legacy of Osman Government Reform fix that somehow got lost in a git merge
  - Legacy of Osman is not longer invalidated and requires both: 
  - Be the Ottomans
  - Either time is before or during the Rise of the Ottomans Situation
  - To help the AI and prevent confusion this Reform is now automatically activated upon gamestart
- Kephalai BYZ bureaucracy: Replace useless +1 num_local_governors modifier with road_cost_on_distance_from_capital
  - M&T has no governor cap so this did nothing
  - Now scales at max maintenance up to -2 proximity cost for each road travelled between Locations
- Replaced the remaining unused `+1 Number of Local Governors` modifiers with Proximity Efficiency:
  - Kingdom rank (`+2.5%`), Empire rank (`+5%`), Breaker of Iberia (`+5%`), and Hegemon of Europe (`+10%`)

#### Stock Market
- Quick Buy and Quick Sell now fill right away instead of leaving resting orders behind
- Fixed Chartered Monopolies not inheriting the Plantation Buildings advance from their overlord or host
- Fixed missing localization on the Charter a State Bank and Bourse alert toggle decisions

### Balance

#### Buildings
- Nerf Settlement building:
  - Migration attraction back to Vanilla level (+1)
  - Pop growth halved (1% to 0.5%)
- Buff Montly Enslavement of (Rural) Slave Market and Slave Center
- Removed vanilla's percentage Supported Building Levels age bonuses (+25%/+50%/+100% in Ages 4–6), which caused buildings that are not meant to use urban slots (Provisions Markets, RGOs, rural buildings) to grant extra free building slots
  - Compensated by raising the Urban Amenities max level in Ages 4–6 (+3 / +8 / +15) and increasing its population scaling (+1 max level per 200k pop, up from 500k)

#### Economy
- Buffed Sand RGOs and reduced the Sand input needed by Glass workshops
- Changed Fiscal Hawk (and the burgher privileges that lowered interest) so they no longer reduce interest rates directly, and instead increase Credit production and loan capacity

#### Government
- Restore global_monthly_control modifier in Legacy of Osman Gov Reform as Vanilla made the values now sensible
- Nerf global_monthly_control and global_integration_speed_modifier modifiers in Leader of the Turks Reform to mirror Legacy of Osman (was stupidly OP)
- Make Feudal Administartion Law give some actual and seemingly fitting Modifiers:
  - Decreased Peasant Enfranchisement
  - Buff to levy recovery
  - Levy maintenance cheaper
- Make Centralization/Decentralization Societal Values affect Cossacks similarly to how it affects Tribes

#### Situations
- Fixed a vanilla bug preventing the Red Turban Rebellions from releasing historic tags if an earlier tag in the release order has invalid release conditions.
- Changed the situation action "Declare War of Regional Supremacy" to only target neighboring tags, preventing rebels from stagnating. The CB can still be fabricated on any valid tag using spies. 

#### Warfare
- Increased reinforcement costs and made unit costs scale up through the ages
- Recruiting units now uses 2x as many goods
- Increased mobilized levy upkeep costs
- Rebalanced fort costs: cheaper in the early ages and more costly in the later ages, to match higher late-game incomes
- Removed supply and auxiliary unit types from mercenary pools so the AI stops hiring auxiliary-only mercenary stacks
- Nerf assaulting, still way stronger than in Vanilla but tone it down a bit:
  - ASSAULT_ATTACKER_MORALE_LOSS 2 -> 2.5
  - ASSAULT_DEFENDER_LOSS 0.25 -> 0.2
  - ASSAULT_DEFENDER_MORALE_LOSS 0.5 -> 0.4
  - ASSAULT_DICE_MODIFIER 3 -> 4

#### Stock Market
- Share prices now drift toward Estimated Fair Value over time and move when actual trades happen at different prices
- Raised the Chartered Monopoly cap from 1 to 3 per market (max 1 per primary good)
- Capped AI hostile takeovers at 1.5x the buyer's market cap, and made AI drop bids if the target grows past 2.5x while under 40% ownership
- Added 7 historical Burgher monopolies with economy decisions

#### Credit & Banking
- Market interest discounts now depend on how much Credit is actually in the market, making it harder to get low interest rates in small markets
- Bank loan rates now depend on the bank's own costs, presence, charters, distance, and borrower risk
- The debt interest penalty now scales up with how much debt you have
- State banks now require owning a large share of a bank to convert one diplomatically, or can be formed by decision once you meet the conditions
- AI banks can now stake up to 99% of their capital on a continuous scale, fixing the issue where they lacked fine control over how much liquidity to keep on hand
  - Also added cooldowns to stop AI banks from spamming loan offers to the player

#### Locations
- Migration attraction malus from overpopulation, approaching pop capacity and population above capacity increased
- Buffed Grand Canal proximity efficiency bonus to +80% to provide an early boost to Chinese proximity.

### Quality of Life
- Added two separate loan buttons in the UI (one to borrow directly from the estates and one from a bank), so you can choose right away where to take a loan
- Replaced the basic buy/sell buttons with a UI to set custom bid and ask prices and quantities
- New Bourse UI for creating companies and chartered monopolies, with a renaming option to make the process more personalized
- Trade good selector on the Charter Monopoly diplo action and Change Mandate button on monopoly headers
- Split Estates construction header into local wealth vs national pool with a tooltip
- Added construction map-marker filters (Crown, Foreign, External locations, Buildings & RGOs, and per estate) in Map Marker Settings and the Outliner header
- Added an indicator in the Bourse showing what each AI company or bank is currently focused on

## 0.3.4

### Fixes

#### Buildings
- Fix a typo causing the Slave Center to enslave 10x more people than intended
