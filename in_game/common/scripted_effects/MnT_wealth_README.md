This is intended to serve as a overview of the wealth system and a guide for how to read it. If you only want to learn how to hook into the wealth system,
for example to take gold from or deposit gold into it, you should look at MnT_wealth_gold_movement.txt. There are guarded effect that allow other 
systems to interact with wealth without accidentally breaking it or needing to understand how it all works.

# Wealth key terms

- Local Wealth/Wealth Pool:     This is the liquid cash available in the location. It is divided amongst local estates.
- Investment Rate:              Per estate, the rate at which local estate wealth is turned into Local Investment. This is the only way the investment pool grows.
                                It is cached yearly in the Estate Update.
- Local Investment:             Investment are hard or intangible assets. Local wealth is invested into the location per estate, raising the 
                                investment level which grants modifier bonuses and estate building max levels.
- Local Neglect:                This is debt held by the estate in a location. It grants negative modifiers and must be paid off before investment can rise.
- Gross Output:                 This is the sum value of all goods produced in a location. It is updated yearly.
- Wage Rate:                    This is the percentage of gross output that is paid directly into local wealth. The wage rate also applies an equivalent
                                production efficiency penalty to pay for itself. It is cached yearly in the Estate Update.
- Estate Raw Power:             This is the local population of the estate multiplied by its political power per pop type before estate power modifiers.
                                Raw Power is used to decide where the national estate spends its money. It is cached yearly in the Survey.
- Estate Relative Power:        This is the percentage of power held by an estate in the location after estate power modifiers. Relative power is used 
                                both as a measure of how to split wages amongst estates, as well as a target that local wealth slowly transitions towards.
                                It is cached yearly in the Survey
- National Estate Seizure:      When estates don't have enough money saved in their national treasury they will seize wealth from local wealth if there is any,
                                then local investment if there is not. If neither pool can cover the payment, the money is still seized and it becomes Local Neglect
- National Estate Investment:   When estates have more wealth saved than their target they will invest that extra wealth into local wealth.
- Wealth Drift:                 Local wealth ownership is dynamic. Estate ownership of the total local wealth pool will slowly drift towards their relative power in the     
                                location. This was done so that doing something like empowering the peasants could have an impact on the decades/centuries of accumulated
                                wealth disparity
- Estate Building Plan:         Each estate saves its local wealth toward one building per location, builds it once it has saved enough, then picks the next.
- Pick Weight:                  The pick favors goods that sell well and goods covered by a town right the owner has granted.

# Code Structure
- Schedule:                     Using the built in monthly and yearly pulses created more of a stutter than I was willing to accept. The scheduler is my solution to that.
                                It batches locations into 12 buckets, one per month based on their ID granted at game start and on colonization. It then uses that ID and
                                delayed events to evenly distribute the work over the days in the month. The same locations will get updated on the same day of the same 
                                month every year.
- Setup:                        Initialize everything
- Survey:                       Collect non time sensitive data, raw estate power, gross output, when the provisions system is merged this will also collect food consumption
- Estate Update:                This handles more time sensitive data relating to the estates. It caches several modifiers so that the update system can accurately project 
                                what 12 months of changes would look like if the relevant numbers/modifiers/rates stayed constant.
- Estate Building Plan:         Runs once a year as part of the Estate Update.
- (Gold) Update                 Use geometric series to project what gold flows would occur over fixed periods of time. This same math allows the gui to show month by 
                                month data even on locations that havent been updated in a year. Necessary because 5% of local wealth per month is not simply 
                                0.05*local_wealth*12. Local wealth is also changing over that period as that money is moved. This is why many simple triggers are cached 
                                during the estate update. This projection can only be accurate if the rates are constant over the entire period.
- Occupation:                   on_location_occupied and on_siege_won only fire when an army directly occupies a location. This misses all auto transfers which was not
                                acceptable. To make this more robust we needed custom logic that ran efficiently.
- Map Modes:                    Map modes read real data, not projected data unlike other gui systems. They use an elastic ceiling and logarithmic scaling so differences
                                between extraordinarily rich and poor locations can still be read at a glance.
- Building Tags:                The mnt_wealth_<estate>_estate_construction_allowed tag on a building type adds it to that estate's plan. mnt_output_<good> and
                                mnt_employs_<pop type> tell the plan what it makes and who works there.
- Display:                      Repeats the Update's math for the gui, so change both together.


