This is intended to serve as a overview of the wealth system and a guide for how to read it. If you only want to learn how to hook into the wealth system,
for example to take gold from or deposit gold into it, you should look at MnT_wealth_gold_movement.txt. There are guarded effect that allow other 
systems to interact with wealth without accidentally breaking it or needing to understand how it all works.

# Wealth key terms

- Local Wealth/Wealth Pool:     This is the liquid cash available in the location. It is divided amongst local estates.
- Investment Rate:              Per estate, the rate at which local estate wealth is turned into Local Investment. This is the only way the investment pool grows.
                                It is cached yearly in the Estate Update.
- Local Investment:             Investments are hard or intangible assets. Local wealth is invested into the location per estate, raising the 
                                investment level which grants modifier bonuses and estate building max levels.
- Local Neglect:                This is debt held by the estate in a location. It grants negative modifiers and must be paid off before investment can rise.
- Gross Output:                 This is the sum value of all goods produced in a location, along with the value of local subsistence agriculture and local 
                                base production of goods multiplied by their current prices. It is updated yearly.
- Standard Wage:                This is the percentage of gross output, less subsistence output, that is paid directly into local wealth. The Standard Wage
                                also applies an equivalent production efficiency penalty to pay for itself. It is cached yearly in the Estate Update.
- Ration Wages:                 A job feeds its worker. Employers pay for the provisions of every pop with a job, and the Standard Wage comes on top.
                                The location pays with a production efficiency penalty equal to the share of its output that the food costs. The output is
                                measured without both wage penalties, or the rate would rise each year. The rate stops at 25%. Pops without a job eat from
                                their estate's local wealth. Forts, military buildings and Slave Quarters buy the food of their own workers. It is cached yearly.
- Subsistence Income:           The workers own their subsistence output, so no wages are paid on it. Instead the subsistence output, less the food the
                                unemployed peasants eat at the provisions price, is paid into local wealth and split between estates like wages.
                                It is updated yearly in the Survey.
- Estate Raw Power:             This is the local population of the estate multiplied by its political power per pop type before estate power modifiers.
                                Raw Power is used to decide where the national estate spends into or seizes from wealth. It is cached yearly in the Survey.
- Estate Relative Power:        This is the percentage of power held by an estate in the location after estate power modifiers. Relative power is used 
                                both as a measure of how to split wages amongst estates, as well as a target that local wealth slowly transitions towards.
                                Peasant enfranchisement can transfer up to 90% of relative power from disenfranchised estates(peasants/dhimmi) to nobles
                                when enfranchisement is below 50% or from Nobles to disenfranchised estates when above 50%. It is cached yearly in the Survey.
- National Estate Seizure:      When a nation's estates have less gold saved than their savings target they will seize wealth from local wealth if there is any,
                                then local investment if there is not. If neither pool can cover the payment, the money is still seized and it becomes Local Neglect
- National Estate Investment:   When a nation's estates have more gold saved than their savings target they will invest that extra wealth into local wealth.
- Wealth Drift:                 Local wealth ownership is dynamic. Estate ownership of the total local wealth pool will slowly drift towards their relative power in the     
                                location. This was done so that doing something like empowering the peasants could have an impact on the decades/centuries of accumulated
                                wealth disparity. The transfer rate is set in the wealth tuning script values file.
- Estate Building Plan:         Each estate saves its local wealth towards cconstructing buildings per location, then builds it once it has saved enough, then picks the next.
                                Currently local investment levels allow an additional simultaneous construction to be started for the invested estate per update. The estate will
                                confirm that it will have enough money within the next few years to start construction before starting a plan otherwise it will wait 5 years before 
                                trying again. If the planned building cannot be built for some reason when the estate has saved enough money, a new building is picked immediately
                                and constructed if it passes.
- Pick Weight:                  Estates choose buildings to save towards based on a set of weights. It favors buildings with higher profit margins, higher existing levels, 
                                buildings that produce goods with higher base priority, goods with higher prices relative to their base price, and estate buildings if they
                                have below 20% relative power. A building the location does not have yet loses weight for every kind of
                                building already there, so estates in crowded places only start something new when it is really worth it. Much of this is recognized based on building tags.
- Reclaiming:                   Every five years the estates look for buildings that are not worth keeping. Each estate takes down one level of the worst building
                                it could have built itself, if its workers would earn at least as much without it. While under 75% of the population works, the
                                workers would farm for subsistence and keep what they do not eat. From 75%, labor is tight and they would take other jobs of their pop type, so the building must also
                                earn a quarter of what those jobs earn per worker. The estate gets half of the current price back in local wealth. Farms are left alone
                                while the province is short of food. Estate buildings are an upkeep cost, not producers, so this test skips them. It also skips trade, infrastructure, government and special
                                buildings, and buildings that cannot be looted.
                                Instead an estate with at least 2 levels of neglect that still loses gold in the location takes down a level of its own
                                estate building that earns the least per level.
- Looting Reach:                How many pixels of location size 1000 soldiers can loot per occupation. Base rates for each looting effect can be tuned in wealth tuning script values
- Looting Intensity:            How much 1000 soldiers can loot from each pixel of location size. Base rates for each looting effect can be tuned in wealth tuning script values

# Code Structure
- Schedule:                     Using the built in monthly and yearly pulses created more of a stutter than I was willing to accept. The scheduler is my solution to that.
                                It batches locations into 12 buckets, one per month based on a numeric ID/index granted at game start and on colonization. It then uses that ID and
                                delayed events to evenly distribute the work over the days in the month. The same locations will get updated on the same day of the same 
                                month every year.
- Setup:                        Initialize everything. Then run an update everywhere after 1 month because game start is so incredibly volatile.
- Survey:                       Collect non time sensitive data, raw estate power, gross output, when the provisions system is merged this will also collect food consumption
- Estate Update:                This handles more time sensitive data relating to the estates. It caches several modifiers so that the update system can accurately project 
                                what 12 months of changes would look like if the relevant numbers/modifiers/rates stayed constant.
- Estate Building Plan:         Runs once per year per location as part of the Estate Update.
- (Gold) Update                 Uses geometric series to project what gold flows would occur over fixed periods of time. This same math allows the gui to show month by 
                                month data even on locations that havent been updated in a year. Necessary because 5% of local wealth per month is not simply 
                                0.05*local_wealth*12(months). Local wealth is also changing over that period as that money is moved. This is why many simple triggers are cached 
                                during the estate update. This projection can only be accurate if the rates are constant over the entire period. This also makes it difficult for
                                several modifiers to work transiently through systems that change rapidly, such as devastation, because the devastation amount may change so much
                                over 12 months, the actual impact on wealth will be snapshots of some arbitrary month of devastation that is projected to the whole year.
- Occupation:                   on_location_occupied and on_siege_won only fire when an army directly occupies a location. This misses all auto transfers which was not
                                acceptable. To make this more robust we needed custom logic that ran efficiently. In summary: if a location is occupied through the hook we check if
                                it is a province capital, if so, the locations in the province enter a watch list, a daily check looks through the watch list and checks for 
                                controller != owner. When that check becomes true for a location an auto-occupation has occurred. A direct occupation on a watched location removes it
                                from the watch list before the check hits it.
- Map Modes:                    Map modes read cached data, not projected data unlike other gui systems. They use an elastic ceiling and logarithmic scaling so differences
                                between extraordinarily rich and poor locations can still be read at a glance.
- Building Tags:                The mnt_wealth_<estate>_estate_construction_allowed tag on a building type adds it to that estate's plan. mnt_output_<good> and
                                mnt_employs_<pop type> tell the plan what it makes and who works there. Mising a mnt_employs_<pop type> tag ignores missing workers
                                for that building as a construction requirement
- Display:                      Uses geometric series to project wealth data from the last update so stale locations look like they are still updating monthly.


