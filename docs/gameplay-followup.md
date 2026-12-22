# December 18 gameplay follow-up

The changes below use the supplied scripts and frozen binaries. SHA-256 was
rechecked before using native addresses.

| Binary | SHA-256 |
| --- | --- |
| Conquer.exe | 97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89 |
| MsgServer.exe | 38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351 |
| Guide.dll | 35373748CA2A55322FA77140C3B818D79E7C4C1CDED85ADD70CFC73417C58761 |

## Lottery

Docker REA 7.2.0 found the MsgServer string adapter.ini at 0x50ef50.
The reference at 0x4bd602 belongs to 0x4bd5e8. It reads Module,
Amount and each Module%d, calls LoadLibraryA and resolves ModuleCreate.
GameServer/adapter.ini names Lottery.dll at index zero. The supplied
GameServer contains that DLL. The list in adapter_cfg.ini covers other
modules. Static evidence does not establish successful runtime registration
or prize delivery.

Both map catalogs resolve 700 to map/map/arena-none.DMap with tile size
256. The Rust asset audit loaded its 96 by 96 grid and 70 sprites.
The supplied npc.ini uses NpcType923 for LadyLuck, and 925–928 and
930 for the observed box profiles, with fixed facing and standby motion
0999209100. This checks catalog mappings only.

The [NPC protocol](protocol-packets.md) and MsgServer 0x482f8e, 0x4836c9
and 0x487114 supply contact and dialog handling. The client changes labels
on completed 2032 pages only. Action 101 returns the offered link at +10.
The client never submits a task ID, charges CPs or selects a reward.

* Market NPC 923 at (212,188) uses cq_action 5050000–55. New entry checks
  27 CPs and a free slot, moves to map 700 at (40,47), records stc(22,1)
  and charges 27 CPs. The old English text says ten entries while 5050025
  compares stc(22,0) to 1000. The client leaves limits to the server.
  An unused entry follows 5050045–55 without the debit.
* NPC 924 at (40,50) uses 5050060–78. Leaving with an unused entry
  requires the extra server choice. Both exit branches lead to Market
  at (294,236). Boxes 925–940 and 942–945 use 5050100–334. The scripts
  check capacity and stc(22,1), mark the entry used, request the lottery
  effect and dispatch action 1508. No client-side prize table is used.

## Combat and shared state

MsgServer 0x483fa9 and Conquer 0x4e5fdb supply 1109 life fields at +8/+12
and kind/sort at +22/+24. Conquer 0x4e7f2c handles 1017. The gate observation
on 1038 used identity +4, count +8, attribute +12 and value +16. A valid
attribute 0 supersedes queued missile projections. Applying this to the
pole (10/17) and training objects (21 or 22/17 on 1039) is defensive
compatibility handling. Only gates (26/21) accept the known rotations.
Zero follows the existing training refill convention. Live 1017 delivery
and refill timing for non-gates remain unconfirmed.

Remote 1017 batches validate appearance before committing a new observed
HP maximum. Late pickup, attack and spell-facing events no longer move or
turn ghosts identified by 0x400 or transforms 98/99. Target damage still
applies. See [combat](actors-combat.md) for 1022, 1105 and death handling.
Boss AI and multi-guild score distribution require further checks.
See the capture and weekly reward observations below.

Guide 0x1000bfdc and Conquer 0x4e1bac handle 2065 relationships. Following
action 16 for the local pupil, suppress late 2066/6 power until a new
2066/1 mentor row arrives. This ordering safeguard can delay display when
power arrives before the new roster. Guide 0x100010f8 and Conquer 0x4c7d66
use +8/+12 for identities, +20 for shared power and +24 for master power
on action 6 only. Live power and contribution accrual remain open.

## Trials, housing and composition

On map 1700, the client retains seal links and lists scripted boss tiles.
These are spawn destinations, independent of current boss visibility.

| NPC | Action | Boss | Tile |
| --- | --- | --- | --- |
| 3605 | 5031793 | HillSpirit | 447,875 |
| 3606 | 5031854 | SwiftDevil | 886,443 |
| 3607 | 5031914 | Banshee | 925,934 |
| 3608 | 5032031 | Puyo | 337,341 |
| 3609 | 5031974 | CleansingDevil | 717,738 |

The game18 runs below extend the earlier HillSpirit observation. Stages,
kills and rebirth remain server-owned. Housing 410060–76 and 410270–93 use permits
721170 and 721174 with 300,000 and 500,000 silver. Shortfalls use received
attribute 4. Unknown balances show costs alone.

Conquer 0x41b2eb/0x41b6b4 and MsgServer 0x48223f/0x46ad54 govern
composition. The 2036 encoder rejects zero and repeated identities and
preserves main, minors and gem order at +8 after the count at +5.
Both four- and five-item cases now have packet tests and live checks.

## Disposable server checks

The authorized game18 lab imported a fresh SQL copy. It ran the bundled
server under Wine and the compatibility account service with Docker
networking disabled. The NPC server used loopback. A direct client
connection stalled at key exchange. Giving the headless client a distinct
loopback source (127.0.0.2) allowed admission. The cause is unconfirmed.

Two fresh accounts created characters using the Rust session API. A
whisper reached the other client on channel 2001. Both clients saw the
team after an invitation and acceptance. The leader observed the member
disconnect, then the returning member joined again and observed the team
dissolve when the leader disconnected. This covers two clients only.
There was no graphical comparison or change to the working server.

After an admission timeout with an edited character, a temporary lab
task provided 80 CPs and a transfer from Twin City to Market. NPC 923
offered link 0 and transferred the character to (40,47) on 700. After
box 925 the database held 53 CPs and a new 700062. The next admission
received that item. A second run with another 80 CPs and box 926 left
106 CPs and a new 700002. Both sessions disconnected during reward
processing. The second trace identified a normal mode-1 add followed by
the [48-byte notification](protocol-packets.md). A later unexpected
creation prompt resulted in a rejected duplicate name. Further checks
used a probe with registration disabled.

Directly inserted inventory rows with owner_id zero never reached the
client. A temporary task using native action 501 instead supplied fresh
160013 boots, pairs of stones (730001 twice, then 730002 through 730005)
and 700013. Six consecutive 2036 requests raised the same boots from
+0 to +6. The final request consumed the two 730005 and the gem.
The database retained identity 770966 with magic3 equal to 6. This
exercise bypassed normal material acquisition and interactive input.

After the 1008 fix, a later reward exposed a second disconnect. A trace
showed 1010/242 with 28 bytes for the local character on map 700.
Its presentation semantics remain unknown. With both narrowly scoped
compatibility checks, the next session entered through NPC 923, opened
925, received 730002 at +2 and stayed connected. NPC 926 refused a
second draw. NPC 924 link 0 returned the character to Market (294,236).
The lab database retained prize 770982, stc(22,1) equal to 2 and
265 CPs after the prior 212, temporary 80 CP grant and 27 CP charge.
The probe did not establish the displayed CP balance or every prize
profile. The four-byte action extension and item fields remain opaque.

## Higher composition and second rebirth

The same isolated server supplied pairs of 730006, 730007 and 730008
plus three 700013 through action 501. The boots advanced from +6 to +9.
Another task supplied blade 410057, stone pairs from +1 through +8
(two +1 pairs) and eight 700013. The client observed every level from
+1 through +9. Starting with the +5 blade each submission required two
stones and **two** gems. Database readback confirmed magic3 of 9 on
both the original boots 770966 and the blade 771002. No ordinary
material acquisition or +10 and higher upgrade was tested.

On map 1700 temporary tasks provided travel, stage and ingredients.
The original seal replies consumed the ingredients and spawned SwiftDevil
(55,000 HP), Banshee (60,460), CleansingDevil and Puyo (65,535 each)
at the tiles above. These were the original creature values.

For a separate test only, the disposable database set monster types
3644–3646 to one life, one attack damage, zero defence and zero dodge.
This checked the unchanged death scripts independently of combat balance.
At (336,341) the client attacked each new identity. Killing Puyo triggered
5032080 and DevilKing10. Its death triggered 5032090 and FurySatan.
The final kill ran 5032100–04 and the database showed stc(61,0) = 4.
The client observed the next identity while the previous corpse was
still visible. No client-side kill or stage was generated.

With that saved stage and a temporary transfer, Yuda 3600 on map 1020
offered 5031024. The tested level 120 profession 15 character selected
Trojan and small build. Tasks 5036010–17, 5036020–21, 5036055,
5036060–68 and 5036070–78 lead to action 1040. The stored profile after
logout was level 15, profession 11, two rebirths and lookface 11003.
This covers one class path with no gear equipped. Other builds, skill
retention and a continuous run with normal boss stats remain unverified.

## Trial handoffs and counters

The other disposable character started at level 120 with one rebirth.
Temporary tasks supplied travel, three 722731 and intermediate counters.
All three NPCs used the original 2031/2032 dialog and reply path.

* FlyingHead 3601 at (607,637) offered 5031163. Accepting consumed three
  722731 via 5031170 and opened the RedLeaf trial. The bag hint counts
  only unequipped items. CleansingDevil's death chain 5032070–74 and
  5032565–66 checks the summoner flag before dropping this material.
* RedLeaf 3602 at (609,633) offered 5031502 with stc(61,11) set to 1.
  Action 5031512 reads stc(61,1). With the test value 12,345 the client
  showed 27,655 remaining. At 40,000 the server followed 5031416 to
  5031480–82 and set stage 2. Unknown or inconsistent reports keep the
  original text.
* Smokey 3603 at (611,638) checks stc(61,21) in 5031525 and 5031650–57.
  At four rounds the server reported 9,600 drained and 12,000 remaining.
  At nine rounds link 0 from 5031556 led to 5031560. The stored stage
  was 3. These are observed handoffs with staged counters. The lab did
  not earn all points or perform all nine rounds.

The route uses cq_generator 4687–4694 on map 1700 and cq_monstertype
3636–3643. Their death actions 5035100 through 5035310 in increments of
30 check stc(61,2) in order from 0 to 7. The last resets that counter
and increments stc(61,21) via 5035314–15 or 5035317–18. The displayed
coordinates are spawn locations, independent of current visibility.
The stage 3 key hint uses monster types 3603, 3607, 3611, 3615, 3619,
3623, 3627 and 3631. Their 5035560 branch can reach 5035060 and
5035077–78 for drop 722727. No client counter, guaranteed drop or
automatic travel was added.

## Guild War capture and repair

Two Rust sessions used the isolated game18 server. The test staged
leaders of two temporary guilds, travel to (85,99) on map 1038 and a
weakened pole. For capture the lab changed data1/data2 from
6140000/7210000 to 100000/7235959. This does not establish the normal
war schedule. The original tasks and combat handlers ran on MsgServer.

* For packet 1109, MsgServer 0x484083
  and Conquer 0x4e5fdb use the runtime identity at +4. Database row 810
  appeared as 104803. Type 10, sort 17 at (84,99) uses face 1137
  (npc.ini NpcType113), max/current HP at +8/+12 and the first packed
  string at +26 for the guild. The client uses that identity for
  contact and attack.
* At 180 HP, a PK-mode attack produced 1022/2 with 300 at +24 and
  1022/14. Both sessions saw the same ID with LabBeta replacing
  LabAlpha and 20,000,000 HP. Actions 150000–150002 and 402792–94
  reset the pole and replace the gates. After logout, the pole and
  both new gates had ownerid 902. The separate cq_map.owner_id still
  read 1. LabBeta's fund rose from 500,000 to 1,491,100. This observation
  does not establish the award formula or end-of-war prizes.
* With the original data1/data2 restored and LabAlpha owning the pole,
  both leaders received the repair link 0. Only the owner received
  the ten-byte input on link 0. The other received a refusal. The
  client translates that specific 2032 response and keeps link 255
  for dismissal. Actions 150010–14, 150020–25 and 150030–32 handle
  the offer, rank test and data0 assignment. Submitting 12000 produced
  a confirmation. Both sessions observed HP increase from 18,000,000
  to 18,070,000 over 65 seconds. The immediate SQL sample still had
  18,000,000 HP and data0 zero, with the owner's fund down 8,000.
  The client makes no local deduction or prediction of repair timing.
* In a second capture starting at 1,100 HP, the owner left the budget
  input open. The 1109 owner change invalidated both the previous
  owner's input and the refusal on the other client. Both revisions
  advanced from 6 to 7 and the input disappeared. This is a client
  safeguard against stale replies. A same-owner refresh leaves the
  offer intact. The winner's reported balance matched SQL at 2,382,188.
  The former owner's client still reported 8,910,895 while SQL showed
  8,019,785. The rewrite now submits one 1107 action 12 with parameter
  zero when the known owner changes away from the player's guild.
  MsgServer 0x481491 routes this to 0x473bf8. Conquer 0x4e6c39
  reads the fund at 1106 +12. This is a client refresh policy. Unknown
  names, initial spawns and repeated updates do not trigger a request.
* With 9,500 starting HP, both sessions recorded `Rank 1: LabBeta (8400)`
  at sample 27 with 800 HP left. By sample 30 ownership had changed.
  The ranking path uses MsgServer 0x44f983 and 0x458669, and Conquer 0x4d3bc3 and
  0x4c77fa. The score is a server snapshot independent of displayed
  damage. The single row does not verify subsequent 2109 rows or
  placement in the interactive HUD. After the refresh, the losing and
  winning clients reported 7,217,527 and 3,184,136 respectively. Both
  balances matched the post-session cq_syndicate rows.

### Guild War HUD and minimap

The Windows `--check-world-ui` export now includes
`synthetic-guild-war-scores.png`. It starts with the normal HUD,
passes five synthetic rows through the status update, checks for
changed yellow pixels in each 17-pixel band and restores the original
status. The entire score region must then match the original pixels.
The 1366×768 export showed all five lines starting 300 pixels from
the right edge. This software check excludes the separate minimap
layer and live pointer interaction.

A separate private Windows build ran the offline scene on map 1038
with a saved status fixture and synthetic scores. The hidden window
used the normal wgpu scene, minimap and HUD passes with an offscreen
color target for readback. At 1366×768 the rows began at x=1066.
The 70×120 minimap began at x=1296. All five sample rows fit to its
left. This checks the rewrite with those names and numbers. It does
not establish native font parity or coverage of every name length.

The [orb control evidence](world-ui.md) for Conquer 0x435590 and
0x437cdc covers Check43 visibility. MiniMap.Ani section 1038 uses
one frame, data/MiniMap/faction.jpg. Control.Ani Button00, Button01
and Button02 supply the plus, minus and expand states. Window focus
and pointer capture are local. They have no MsgServer request.
The original test build consumed left presses within the displayed minimap.
The [December 21 correction](world-ui.md#input-over-an-expanded-map)
limits that capture to the buttons during clicks and held movement. Focus loss,
cursor departure, modal transitions, hiding the map and releases
handled by a higher panel discard the pending button press.
This input safeguard follows the existing HUD focus policy. The
single-frame map retained its size through both button toggles.
The [original draw path](world-ui.md#december-21-minimap-controls)
confirms that both controls preserve the single frame's dimensions.

The private harness called the client's left-button handler and
delivered focus changes through its window event handler. The captured
draws showed both down frames and their releases. A body press at
(1316,65) left held movement off and the player stationary. Focus
loss during an expand press cleared its down state. Releasing zoom
outside the button left the previous zoom state intact. The five
rows survived those events and disappeared when the fixture cleared
the list. Regression tests also exercise the logical control positions
and boundary pixels at widths 1024, 1366 and 1920. The run used
programmatic input without a live server or physical mouse.

## Guild Director

Two rank 100 leaders formed a team on 1002 and contacted NPC 10003
at (398,392). The leader selected links 7, 2 and 0. Task 10111
starts 10420, continued in 80001041. Task 10112 reaches 10423
(type 713). The server returned 10424. Neither session immediately
listed the other guild. On fresh admission LabBeta listed LabAlpha,
while LabAlpha's list remained empty, including after requesting
1107/12. Both cq_syndicate rows contained the other guild's ID in
ally4. LabBeta could still damage the pole in PK mode and could not
set its repair budget. The result applies to this configuration.

The follow-up traced the discrepancy to packet order and ID-only
updates. LabAlpha received 1015/21 naming LabBeta **before** its own
1106, then 1107/7 with ID 902. LabBeta received 1106, 1107/7 with
ID 1, then 1015/21 naming LabAlpha. The previous client discarded the
early relation and required a name in 1107 itself. Dissolution sent
1107/8 to both clients and cleared both SQL rows, but the old client
retained the displayed ally even after 1107/12.

Conquer 0x4e6c39 reads 1106, and 0x4dd546 handles 1015/21 and /22.
The four observed 1107 changes were 12 bytes, action at +4 and
other guild ID at +8. Actions 7/8 add/remove an ally and 9/10
add/remove an enemy. The rewrite tracks up to 32 IDs per list,
preserves them across same-guild 1106 updates and resolves names
from the session cache. An unknown addition uses the existing bounded
1107/6 lookup (Conquer 0x4c9da6, MsgServer 0x481491 to 0x47620d).
A 1015/3 lookup response alone cannot reinstate a removed relation.

The rewrite clarifies the two-leader prompt, success and dismissal
choices after assembling the entire page. Actions 10430–35 cover
dissolution via task 10122 (type 714 at 10433). The prompt now
distinguishes ending an alliance from disbanding the guild. The
15-byte field and links remain server-owned. Enemy declaration and
removal use 10400–05 and 10410–15 (types 711 and 712). Only the
declaring side received those changes. No dialog text creates an ally
or enemy locally.

In the corrected two-session run LabAlpha declared LabBeta an enemy,
then removed it. Only LabAlpha's enemy list changed. The leaders then
formed an alliance. Both sessions listed their counterpart immediately
and after disconnecting and logging in again. LabAlpha ended the
alliance through the Director. Both lists cleared before a refresh and
stayed empty afterwards. All five ally and five enemy columns were zero
on both guild rows. These checks exercised the session API headlessly.
The Director's revised enemy wording was tested separately with fixtures.

## Weekly Guild War reward

On map 1038 the Guild Officer at (44,60) is cq_dynanpc row 820.
The lab received a 20-byte 2030 with runtime ID 104839 at +4, face
8160 at +12, kind 2 and sort 1. NpcType816 in npc.ini maps to simple
object 0211 and standby motion 999001100. The client matches the map,
tile and profile and sends [ordinary contact and replies](protocol-packets.md#native-npc-conversations-2031--2032-and-portal-requests)
using the received identity and offered link. It never submits an
action number, calculates a reset time or credits CPs from text.

* Action 2030017 specifies Sunday 23:58–23:59. Actions 5043050–51
  reset data0 and copy the map owner to data1 on row 820. Action
  5043000 checks Monday through Friday. Claim task 5043005 follows
  5043006–08 to check the winning guild, rank 100 and unclaimed flag.
  5043035 initializes a missing winner from the map owner.
* 5043010 sets data0 to 1 and 5043009 credits 3,000 CPs. The extra
  inventory check and item 723467 in 7234051–53 and 7234060–61
  belong to the April 19–May 23, 2008 event. 5043011–14 announce
  and acknowledge the ordinary payout.
* In a weekday test we staged LabBeta as the unclaimed winner and
  traveled to (45,60). The rival leader received 5043015 and stayed
  at 265 CPs. LabBeta's leader selected link 0 and attribute 30
  rose from 3,000 to 6,000. The first staged run had supplied the
  starting 3,000. The client received no bonus item. Repeating the
  claim immediately and again after fresh admission produced 5043025
  and no further increase. Both balances matched SQL. The immediate
  database sample still showed data0 zero.
* **Server persistence gap.** After stopping and restarting the same
  disposable container without staging a new winner or resetting the
  flag, the pre-launch readback showed data0 zero and data1 902.
  The leader retained 6,000 CPs. The server accepted another claim
  in the same week and saved 9,000 CPs. It again refused repeat
  requests in that running instance. This observation is specific to
  the lab shutdown and database configuration. The cause, clean native
  shutdown behavior and scheduled Sunday reset remain unverified.
  The client continues to use the server balance and decisions.

## Player targeting, death and revival

Reused the verified [combat analysis](actors-combat.md) for the hashes
above. Conquer 0x4be685 handles 1022 kind 14 as a kill. MsgServer
0x476bd8, 0x41e013 and 0x452254 check attack targets and range.
In the first two-client run, the rewritten client rejected a visible
player as missing. In the repeat, the target had zero in the 1014 HP
field at +48 and no attribute 0 while its own client reported one HP.
Even a projected zero after a hit cannot establish death. For player
IDs from 1,000,000 the physical attack and pursuit checks now use
presence, death motion, flag 0x20 and ghost state. Creature and siege
HP checks remain in place. The server decides whether an attack lands.

Conquer 0x4e7f2c receives 1017. At 0x4a9066 and 0x4a8546, attribute
26 bit 0x20 without 0x400 leads to 1010/137 after three seconds.
MsgServer 0x4198bd handles death and 0x45d64a case 0x89 calls
0x41e551 to set ghost status and add 980,000,000 or 990,000,000 to
the appearance. The client now checks both attribute 12 and the flag
when blocking actions and hiding skills. Skipping a redundant request
if the ghost form arrives first is a client reconciliation safeguard.
Only entering 0x400 starts the 20-second countdown. Unrelated status
updates also preserve the separate 1016 weather state (MsgServer
0x485b62, [packet notes](protocol-packets.md)).

Conquer 0x4de50f, 0x438cb2, 0x45fd5c and 0x4a8294 cover CountB
and revival controls. Magic.Ani XpSkillType0 and XpSkillType5 use
data/main/XpSkillType0.dds and data/main/Relive01.dds at logical
(width − 100, height − 173) and (width − 50, height − 173).
The HUD refreshes when blessing eligibility changes with panels closed.
The Windows offline HUD check compared the two icons before and after
the wait and after adding blessing attribute 18, and checked clicks for
both commands. MsgServer 0x45d64a case 0x5e calls 0x41e34c for
1010/94 with data 0 for ordinary revival or 1 for revival in place.

In game18 two adjacent Rust clients on 1038 observed death at 0x20
and ghost form 980011003 with flags 0x420 about 3.1 seconds later.
The victim started with one staged HP. Its client blocked early revival
and a ghost attack. Ordinary revival after 21 seconds moved it to
map 6001 (30,76) with 97 HP, lookface 11003, zero flags and no
countdown. The other client removed the player. This was headless.
Both form variants and split update orders have regression coverage.

### Revive Here checks

The HUD, click handler and network session now share the same
revival eligibility clock. Without a start time both buttons remain
dim even if 0x400 is present. The countdown uses the same duration
and compares elapsed time before converting the animation fraction
to floating point. Tests cover a missing clock, one nanosecond before
20 seconds, the exact deadline and clearing the ghost flag.

After verifying the hashes above, REA 7.2.0 confirmed that MsgServer
0x4540c6 compares the expiry from 0x453fd5 with the current time and
returns zero when expired. The client uses received state for blessing
eligibility. StatusTips.ini section 18 names Heaven Blessing and maps
it to BlessFlag. Setting god_status alone in the disposable database
produced neither attribute 18 nor a recognized blessing flag in this
run. The client still blocked Revive Here after the wait.

The supplied cq_itemtype row for 1200000 points to 5042540. The
action chain consumes the small Praying Stone, plays self bless and
runs action type 1083 with += 72. The client requests ordinary bag
use with 1009 action 4 and parameter zero and waits for server updates.

For the successful game18 run the test character used its prior
265 CP balance. Shop.dat Shop25 item 13 and cq_goods 1135 both
identify 1200000 at shop 2888. The client purchased one stone, received
it in the bag and used it. The stone disappeared and the balance fell to
129 CPs. Attribute 18 was 259842 with flags zero. Checking only the
blessing bits would have disabled Revive Here in this session.

On map 1038 the one-HP character died and became a ghost. The client
blocked immediate revival. After 21.08 seconds it requested 1010/94
with data 1. The client stayed at (45,60) with 97 HP, appearance
11003, flags zero, attribute 18 at 259812 and the countdown cleared.
The nearby client saw the same actor transition to Motion::Revive.
These checks used headless sessions. The Windows HUD export verified
icon changes and click dispatch separately. Interactive animation
timing and a live blessing expiry during the countdown remain unverified.

### Blessing expiry and renewal

REA 7.2.0 on the same binaries confirms that Conquer 0x4e7f2c
handles local 1017 kinds 18, 19 and 21 with the update argument set
to one. At 0x4e832d it passes the low value dword from wire offset
16 plus 12 per row to 0x4ced67. For an existing entry this calls
0x4cdb16, which stores the duration at +0x24 and current time at
+0x20 before formatting. The rewrite now refreshes receipt time
even on identical positive durations. This covers Heaven Blessing,
double EXP and curse. The independent ghost timer stays unchanged.

MsgServer 0x453fd5 unpacks the expiry hour, day, month and year
from the field at +0x7b4 with minutes and seconds set to zero.
0x4540c6 computes time left. The client uses the received duration
and 1033 clock, with no database or host date dependency. The
tooltip maps the fixed receipt deadline onto that clock. Previously
it added whole remaining seconds to the current time, which could
shift the displayed hour near a boundary or after reaching zero.
The calendar test spans midnight and later clock samples.

Local time reaching zero leaves server state intact. A synthetic
1017 update clearing attribute 18 removes the icon and, absent other
blessing flags, disables Revive Here. The Windows HUD fixture checks
clearing during the wait, clearing after it and renewal, including
the status slot and both revival button images. These fixtures
do not establish which packets arrive at natural expiry.

The isolated game18 container was stopped. Its staged database and
private traces stay separate from the working server and SQL baseline.

## Client checks before sending actions and housing guidance

Rechecked both executable hashes above and reused the recorded REA findings.
These queue checks are client safeguards for delays between input and a
socket write. They do not change the original server rules.

* **Revival.** Conquer 0x4a8294 and MsgServer 0x45d64a / 0x41e34c
  use 1010/94. Before sending, the worker compares identity at +8 with
  the character and movement snapshots, checks for a stationary step
  and active map, and repeats the 20-second eligibility check. Mode 1
  at +12 also requires current blessing. The worker stamps +4 at send
  time. Losing blessing alone leaves mode 0 available.
* **Guild War.** The [gate checks](dec17-gates-trials.md) and
  [PK controls](pk-chat.md) apply to map 1038. The client now repeats
  the gate and pole checks for pursuit, repeat attacks and queued 1022
  actions 2, 25 and 21 before spell encoding. A switch out of PK or
  Team stops further targeted attacks. The worker uses the latest
  received mode. Ground casts and map 1039 training have separate rules.
  MsgServer 0x476bd8 still decides combat outcomes.
* **Crafting.** Conquer 0x4b2c03 supplies the fuse.ini preview.
  When a selected material leaves the bag or fails the existing item
  checks, Dialog54 exits preview and keeps the other eligible materials.
  The worker checks 1028 count +10 and IDs +12 against current bag
  ownership, suspicion and bonus, and 2036 count +5 and IDs +8 against
  composition rules. Both cancel on death, trade, booth or transition.
  MsgServer 0x486556 / 0x46c2d0 and 0x48223f / 0x46ad54 decide results.
* **Quests.** A non-cancel 2032/101 answer now requires the movement
  epoch at 2031 contact as well as the current page, offered link and
  nearby NPC. Link 255 still closes a stale conversation. See
  [the protocol](protocol-packets.md) and MsgServer 0x482f8e / 0x4836c9.
  The housing prompts are a local extension based on the
  [exchange recipes](dec16-combat-crafting-quests.md) and
  [Housekeeper checks](dec17-multiplayer.md). Each route suggests one
  exchange using bag entries or lists the ore missing for the next one.
  Copper counts toward both alternative routes. The hints never alter
  links, spend items or predict task acceptance.

Workspace tests covered the revival boundary and revoked blessing, gate
mode changes, missing or changed materials, partial furnace selections,
both housing routes and a corrected NPC conversation at unchanged
coordinates. The Windows headless world UI export produced 167 PNGs.
Inspection of the synthetic Stonesmith panel showed the guidance and
both choices on separate lines. The blessed revival fixture showed both
controls at the right edge. No sockets, audio or GPU were used for this
export. Live changes between queueing and sending remain unverified.

## Death, Guild War, crafting and NPC follow-up

The original behavior evidence above and the frozen binaries identified at
the top of this document apply to these client changes. The queue checks
below are local safeguards for the interval before a packet is written.

* **Death and revival.** The local fall now uses the earliest received
  death time across 1022/14 and status 26. Leaving dead or ghost status
  discards the stored fall direction. A kill received before that transition
  and processed later cannot reinstate it. A remote 1010/79 facing update
  preserves action 180's original clock and sequence. See Conquer 0x4b7305,
  0x4be685 and the [facing packet evidence](inspection-trade.md).
* **Guild War.** Gate and pole conversations are retired on 1010/132
  or NPC removal 2031 event 2, even before a replacement arrives.
  Local view pruning also retires conversations when the NPC leaves the
  18-cell view. No repair, ownership change or cancellation is fabricated.
  See the [gate replacement evidence](dec17-gates-trials.md).
* **Items.** The worker rechecks 1009/19, 20 and 28 equipment and material
  IDs at +4 and +8 against the current bag. It rejects stale inputs, trade,
  vending and invalid life state. Improvement rechecks durability and a
  nearby type-6 artisan. Enchantment checks equipment and gem type separately.
  See [item packet evidence](protocol-packets.md) and
  [the original service checks](dec16-online-transactions.md).
* **Quests and NPCs.** Each queued contact or non-cancel answer retains
  the resulting dialog revision locally. The worker requires that same
  active pending conversation, the original movement epoch, a living player
  and the NPC in view. A superseded request cannot clear the newer page.
  A cancel keeps its original wire format and can still dismiss a page
  after movement. See [the 2031/2032 evidence](protocol-packets.md).

The regression cases use controlled packet order, including a delayed kill,
both ghost update orders, a gate despawn before or after the finish record,
an artisan disappearing, an NPC leaving view and an epoch change while a
reply waits. These tests do not measure animation timing on screen or
reproduce a live network race.

### WuxingOven upgrades

Ordinary 2036 action 0 composition stops at +9 (MsgServer 0x46ad54,
Conquer 0x41b2eb and 0x41b6b4). The client directs players with +9
through +11 equipment to WuxingOven and reports +12 as the maximum.
NPC 35016 uses the standard 2031/2032 conversation. Task 5059020
checks level 130. Checks 5059040, 5059540 and 5060040 require 12, 25
and 40 DragonBalls (1088000). The boots branches 5059370, 5059870 and
5060370 check slot 8, item type, bonus and repair, then consume the
materials and change the bonus through server actions 506 and 517.

Three isolated runs used a level 130 character and equipped boots
160013. Temporary setup actions supplied the items and starting bonus,
and the lab placed the oven near the character in Twin City. The oven's
task chain was unchanged. A first attempt supplied only 32 of 40
DragonBalls, so the final +12 setup used two grants of 20 before contact.
The headless client and the saved database agreed in each completed run.

| Starting bonus | DragonBalls spent | Final bonus | DragonBalls left |
| --- | --- | --- | --- |
| +9 | 12 | +10 | 0 |
| +10 | 25 | +11 | 0 |
| +11 | 40 | +12 | 0 |

Private records are in the npc-silent18 lab under oven9b, oven10b
and oven11c. Other slots, travel to the Market and on-screen interaction
were outside these checks.
