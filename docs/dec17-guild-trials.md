# Guild gates, combat, trials and Market services

Rechecked Conquer.exe, MsgServer.exe and Guide.dll against the
[frozen hashes](dec17-multiplayer.md) before using existing REA evidence.
The disposable server ran the supplied binaries with a staged character,
guild ownership, inventory, travel, reward balances and quest statistics.
The probes used the Rust session API without rendering, real accounts or
the working server. Private traces are in the creation-pair-01 lab.

## Owner gate operations

The [1017 gate updates](dec17-training-siege-services.md) also worked
for manual rotation. PairBeta held rank 100 in guild 2. At (224,178),
contact with right gate 105151 offered entry on link 0, opening on link
1 and cancellation on 255. Opening changed 277 to 287 with no damage.
Closing on the next page's link 0 restored 277 at full health. Tasks
5030170–186 and 5030190–200 check ownership and rank. The client now
distinguishes entering the castle from opening a gate in the prompt.

For the damaged left gate we staged data1 = 1, look 251 and life 100.
At (165,211) the owner confirmed link 0. The guild balance fell from
500,000 to 400,000. ID 105145 was replaced by 105157 with look 241 and
10,000,000 HP. Tasks 5030130–131, 5030150–157 and 402770–771 recreate
the gate under the map owner. The replacement belonged to guild 1 in
this staged test. This did not exercise capture, alliances, scores or
reward distribution.

## Training and presentation

At level 40 with 100 Strength and level 3 Blade proficiency, a 410057
equipped through 1009/4 produced 18 physical hit results against stake
100339. The session received 1104 action 0 for weapon 410 up to 332 EXP.
Character EXP rose from 0 to 15. After jumping away and unequipping,
the database confirmed both amounts and durability 2,599 of 2,599.
These measurements establish neither a universal XP rate nor long-run
durability behavior. See [the training map and repeat loop](dec17-training-combat.md).

Conquer 0x492b93 and helpers 0x491a08/0x491a82 step the projectile until
arrival. The 33 ms cadence is still an estimate. The client interpolates
the final partial step to the target over the entire tick in both tracked
and fallback paths. This prevents early disappearance before the scheduled
impact. No particle validation was relaxed. The [asset audit](dec17-training-siege-services.md)
still applies.

## Second rebirth and ghost form

The previous hint interpreted the true branch backwards. At level 120
and one rebirth, 5031743 routes stc(61,0) >= 1 to refusal 5031760.
Stage 1 left all materials untouched. With stage 0 the same character
received the confirmation at seal 3605 on map 1700. Link 0 went through
5031775, 5031790 and 5031795–97. Actions 5031797, 5031791 and 5031792
consumed 722723–725. Action 5031793 spawned HillSpirit, type 3632,
look 153, at (447,875) with 50,000 HP. The parallel stage comparisons
at 5031803, 5031863 and 5031923 also route true to refusal. Puyo uses
5031983 and requires stage 3. Only HillSpirit was summoned live.

On approach the server reported the hero's death via 1022/14, then
0x20 and 0x420 with look 990012002. After waiting for the 20-second
revival window, 1010/94 restored look 12002, HP 655 and flags 0 at
(611,645) on the same map. For [remote and local presentation](actors-combat.md)
use both the ghost transform and flags until both clear. Conquer 0x4e7f2c
and MsgServer 0x416dd7 supply the form context. Both attribute arrival
orders have synthetic coverage. Boss defeat and the complete quest chain
were not exercised.

## Socket creation and composition

Market NPC 1550 at (263,249) uses ordinary 2031/2032 task links
(MsgServer 0x482f8e and 0x4836c9). The client translates known complete
pages and retains every server link. This is separate from inserting
and removing gems at artisan 35. First socket tasks 5039202, 5039205,
5039230 and 5041250–80 checked worn boots in slot 8, socket fields and
durability, charged 12 DragonBalls and changed [0,0] to [255,0].
The second socket path 5057000–08, 5057910–19 and 5058730–55 charged
seven 1200006 and changed [255,0] to [255,255]. Selecting boots could
spend materials immediately. The client displays costs before selection.
The single-drill probability was not tested.

After unequipping the 160013 boots, three 2036 submissions using pairs
of 730001, 730001 and 730002 raised the same item to +1, +2 and +3.
The database retained both sockets and +3. See [MsgServer 0x46ad54](dec17-multiplayer.md).
Higher levels requiring gem materials remain unverified.

## Mentor rewards

Guide.dll 0x1000685b sends 2067/6 first, one 2067/5 per matching row,
then 2067/7 only if it sent rows. The daily tab clears on reset and
publishes a complete list on the end marker. The server sent only the
reset even after staging contribution rows and restarting the lab.
Nonempty rankings have packet tests only. A staged [reward balance](mentor.md)
of [600,1,100] became [600,1,0] after claiming one 730001. Live accrual
and 2066/6 power changes remain unverified.

The test character, temporary items, quest counters, mentor test rows,
guild funds and gate records were restored or removed before stopping
the disposable server. Fixture snapshots remain in the lab.
