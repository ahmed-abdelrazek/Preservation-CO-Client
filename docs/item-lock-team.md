# Item Lock and Team

## Evidence

Docker REA 7.1.0 analysis of the frozen 5065 executables on December 15.
SHA-256 for Conquer.exe is
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`.
SHA-256 for MsgServer.exe is
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.

## Item Lock

Conquer 0x417c56 selects the Control.Ani EquipTie artwork. UnTieIco
pairs with TieBtn, TieIco with RavelTieBtn or ReTieBtn depending
on the pending bit. GUI.ini 329 places the frame, slot 2191, lock 2190,
item name 2044, instructions 2066, submit 2188 and close 1180.
The December 13 recording shows the bag beside the panel.
The rewrite accepts right-click from the bag or a drag to the panel.
Clicking the slot clears the selection. Dialog15 confirms the change.
The UI and session both recheck the selected item against the latest
owned snapshot before dispatch.

Conquer 0x4b9dbe writes 16-byte 2048 with identity at +4 and action at +8.
MsgServer 0x475dd3 dispatches 0 to lock or cancel a pending unlock,
1 to request unlocking and 2 to look up the contract date.
0x465520 changes the server flags. 0x416f1e processes matured contracts.
Only server updates drive the owned state and five-day unlock date.
See [lock flag and trade evidence](inspection-trade.md) for +9
flags, +12 date, partner restrictions and login review.

### Live item lock checks (December 20, 2026)

The muted Windows client used the isolated original MsgServer and
PlayBeta's sword 770960. The harness used session commands to unequip
the sword and request lock changes. It simulated focus and mouse events
for the login reminder at 1024×768. Captures and state logs are under
`private-validation/server-lab/unlock31`.

🟢 **PASSED** — Locking changed the bag item's flags from 0 to 1.
Requesting an unlock changed them to 3. The client and the server's
`ghostcontract.timeout` both showed 20261225. No reminder opened
during play. After reconnecting, the reminder showed one unlocking
item and the client still held the same date.

🟢 **PASSED** — Clicking Cancel on the row opened a confirmation.
Dismissing it left the request pending. Confirming on the second
attempt removed the contract, cleared the client date, restored flag
1 and closed the review.

🟢 **PASSED** — The player requested another unlock and disconnected.
The lab changed only that new contract's date to 20261219, leaving
the item flags at 3. On login the server removed the expired contract
and cleared the lock. The client showed flag 0 and no reminder. After
re-equipping and logging out, the database confirmed the unlocked
sword in slot 4 with no contract. This tested expiry on login with
an aged contract. The full five-day wait was not observed.

## Team

Conquer 0x42b898 initializes GUI.ini 141. 0x42bb12 draws Dialog19.
0x42bce3 assigns up to five member portraits and switches Control.Ani
buttons 190/191 (create/join), 192/194 (invite/dismiss), or 193/196
(leave/follow). Button195 has a disabled frame. 0x42bf45 disables kick
on the first portrait. Button197 opens the setup group, GUI.ini 268
controls 1650 through 1652, Check190 through Check192 at 0x460002.

MsgServer's 1023 dispatcher at 0x47fbd6 uses action at +4 and player ID
at +8. Creation 0 calls 0x42b367, which attaches the new team via
0x42bcb4. Requests 1 and 4 are applications and invitations. The corresponding
acceptances are 5 and 3. Leave 2 goes to 0x42ba86, dismissal 6 checks
the leader and calls 0x42bc0f, and kick 7 calls 0x42bb4b.
On the creation acknowledgement the first portrait comes from the server's
own character record. A subsequent member row updates it by identity.
Received 1017 HP and maximum HP updates also refresh matching team rows.
Creation via 0x45bda4 and 0x45beb0 calls 0x45c1df. This initializes
+0x1c and +0x20 to zero and +0x24 to one. The last field matches
the action 12 setter at 0x45c602, so item pickup starts restricted.
Actions 8/9 toggle recruitment, 10/11 silver and 12/13 item restrictions.
Docker REA 7.2.0 rechecked the full MsgServer 0x47fbd6 switch on
December 26. Action 14 looks up the other player, replaces the payload
ID with the sender and forwards the packet via +0x144. It does not
assign a captain. No in-place promotion was found in this dispatcher.
The paired [captain change](dec16-online-transactions.md#graphical-journey-and-trade-recovery-december-26)
used a new team after logout. Guild Director leadership transfer is
a separate guild operation.
These branches return without directly echoing 1023. For example 0x45c46e
sets +0x20 and propagates the silver restriction to team state.
The UI projects settings after successful queueing and applies any received
updates. The server still authorizes pickups and roster changes.
The 1026 builder 0x480a6b sets size 0x90, action at +4 and count 1
at +5, copying a 28-byte row to +8. Decode only the counted rows.
See [packet layouts](protocol-packets.md).

## Portraits and minimap

Conquer 0x4d920a sets the portrait width and height to 46. The drawing
loop at 0x4d96da and hit test at 0x478bb2 exclude the local ID.
Portraits sit flush right, with 20 pixels between them. HP fills the
rightmost five pixels from the bottom, yellow or red below one third.
In teams Recording 2026-12-15 224815.mp4 at 00:18 and 00:52, the first
portrait starts at game coordinate (978,176), below the 128-pixel minimap
plus the 48-pixel offset. At 00:27 the distant captain's face is dimmed
while the gold star remains on the minimap. The draw routine overlays
0x77000000 for absent teammates and uses the visible actor's nobility
badge beside a nearby portrait. The rewrite uses the received actor set
for this distinction and only queries distant teammates.

The original hover loop checks for more than 500 ms on the portrait and
more than 2,000 ms since the previous query for that member. Magnifier in
common.ani advances every 300 ms. At 0x4d9e1e the call to 0x4c0578 puts
the target ID in both +8 and +12 of 1010 subtype 106. MsgServer 0x45d64a
checks the requester's team via 0x42b46c, tests membership with 0x45cff0,
looks up the requested player and compares both 0x41cdd8 map IDs before
replying with coordinates at +16/+18. The native client 0x4c06dd records
the most recent result. At 0x485c8c the animated Friend marker lasts
through 6,000 ms, advancing every 30 ms. Visible nonleader teammates
also use PlayerFlag frame 3. All three marker types use the same map
projection and crop as the local player.

The captain has a separate server push. MsgServer 0x42bd10 verifies
leadership and sends 1010 subtype 101 to same-map teammates via 0x45d4ff,
with captain ID at +8, map at +12 and coordinates at +16/+18.
Conquer 0x4c06dd stores these coordinates for nonleaders and 0x485c8c
draws TeamLeader frame 0 while the sample is under 8,000 ms old.
The rewrite prefers the visible captain's actor tile while in view to avoid
lag behind the latest movement. The timed sample covers distant captains.
Transfers reset both caches. A team query never cancels a
combat or movement request.

## December 16 review

Rechecked both SHA-256 hashes above before using Docker REA 7.1.0.
The supplied Confirmation screenshot shows a quality light and the full
inventory tooltip. The unlock row uses the existing server item identity,
2048 unlock date and 0x465658 quality rendering at the 34px slot size.
It has its own read-only hover target. Only the review and cancellation
controls handle clicks. Rendering and hovering send no item requests.

Conquer 0x42b898 and 0x42bb12 use GUI.ini 141-2019 and 141-2021/2022,
Control.Ani ChkAutoGroup and GroupapplyPic/GroupinvitePic. The December
15 team recording shows the lower strip reserved for this control.
The portrait hover name has no HP suffix. The bar still reflects HP.
At the owner's request the rewrite moves the strip and hit targets down
16 pixels to y=192. The first name starts at y=176, leaving 11 pixels
below Path Finding. This local layout adjustment has no server interaction.

At 0x42c09e solo Auto Join changes the client flag at +1dc8. Captain
Auto Invite changes +1dc9 and 0x4c317e constructs 20-byte 2045, subtype
0 at +4, enabled byte at +8. MsgServer 0x48259e checks team leadership,
updates the team via 0x45c203 and distributes the change via 0x45c274.
0x45d128 uses 0x482537/0x482563 to report the current switch (subtype 2)
and visible team membership (subtype 1, actor, captain and count at
+8/+12/+16). Conquer 0x4c2fce handles subtypes 0, 1 and 2.
0x4c2a88 scans at 30 seconds with 60-second per-target suppression.
0x4c20fe and 0x4c22fc send ordinary 1023 actions 1 and 4 to captains
with space or ungrouped players respectively. Membership still requires
server updates.

Docker REA 7.2.0 on the same Conquer hash shows 0x4c2a08 clearing the
candidate list at +1dcc and reading visible actors by increasing index
via 0x4c953c. It appends identities at +3c above 999999 when flag 0x20
at +0c is clear (0x486f86). This preserves actor list order.

**Recruitment priority follows visibility order.** For remote players, the 1014 handler
at 0x4ea441 looks up the wire ID at +4 via 0x4c95e5. On the new actor
path it calls 0x4c8f63 at 0x4ea648. That routine rejects duplicate IDs
and appends the actor via 0x4ca2f9 to the collection at manager +4.
The cull at 0x4c9ac5 calls 0x4941a2 at 0x4c9bb4. Its two copy paths
(0x4942bf and 0x494303) shift one side of the erased entry and preserve
the remaining actors' relative order. Thus the ordinary spawn and cull
paths give visible insertion order. A culled player added again goes
to the end. This concerns local scan order, independent of the order
in which the server accepts requests. Map restrictions remain unverified.

The Rust worker tracks player IDs in visibility order alongside the
bounded actor map. A refresh keeps the player's place. Each scan checks
current flags and team membership, so temporarily ineligible players
keep their place too. Removal and culling drop the ID, and clearing the
scene resets the list. Actor snapshots retain their existing ID order.

Conquer 0x42bed8 enters 0x4a724c, setting movement action 3, roster
entry zero as target and the follower's roster index as spacing.
0x4a4082 dispatches 0x4d62ae, which recomputes the offset using
0x4b47f4 and direction tables 0x53636c/0x53638c. An empty route can
wait in substate 3. Losing the actor enters substate 6. The effective
view limit comes from 0x4c9ac5 and 0x482396, which cull at an absolute
delta of 19 or more on either axis. MsgServer 0x47fb2f handles team
actions without a separate Follow command. The subtype 101 minimap
sample does not extend visibility. The rewrite uses normal worker-paced
movement with a 100 ms replanning interval. For an obstructed offset, a
bounded search checks reachability within the 37 by 37 view, rejecting
closed corners. It prefers the closest reachable offset within three
tiles, waiting without dropping Follow if there is no route. The normal
movement planner still routes to the chosen tile. Timing and fallback
selection are compatibility choices.

**Follow on target loss.** Docker REA 7.2.0 shows 0x4d62ae resolving
the target at +0x12c with 0x4c95e5. If lookup fails and the target is
not the local player, it writes 6 at +0x128, calls 0x4d5660 and returns
without computing a new route. The dispatcher at 0x4a4082 checks 6
before dispatching action 3, so it stays idle on subsequent updates
while that state holds. There is no portal request in this branch.
The separate [portal check](protocol-packets.md#native-npc-conversations-2031--2032-and-portal-requests)
at 0x4a83c0 uses the moving player's own nine-cell neighborhood.
Losing the captain does not itself cause a crossing. A member already
within entrance range could independently trigger ordinary travel.
This is static evidence, separate from the live Rust client checks below.

**Standing on an entrance in the original client.** Docker REA 7.2.0
on the hashes above shows the local update calling 0x4a83c0 at
0x4a8704. Before looking up any entrance, the routine requires movement
substate 6 at +0x128, flags 0x20 and 0x400 clear at +0x0c, and pose
100–103, 105, 501 or 502 at +0xd4. It checks the current tile and eight
neighbors via 0x4813c7. On a match it builds action 85 at 0x4a84c7 and
sends via 0x4ba628. This path checks the player's own state and position.

Follow action 3 at +0x124 and movement substate 3 at +0x128 are separate.
In 0x4d62ae an empty route can call the idle routine 0x4d5660 and then
overwrite substate 6 with 3. A follower can therefore look idle on the
entrance without sending action 85. This is consistent with the owner's
observation. On a missing remote captain the loss branch instead leaves
substate 6, so the next update can check an entrance if the other conditions
hold. No unconditional exemption for team members was found here.
This does not establish the exact frame order in the owner's session.
The Rust stop-before-entry rule below avoids depending on that timing.
On the server, MsgServer 0x45d64a dispatches the individual player's
general action (case 0x55). The live split rosters below confirm that
the captain's transfer alone did not move the other team members.

## Live two-player team checks (December 20, 2026)

Two muted Windows clients entered map 1038 on the isolated original
MsgServer. The private harness simulated focus during scripted mouse
presses and releases at 1024×768. It used the normal movement planner
for destination commands. Captures and both clients' snapshots are
under `private-validation/server-lab/team32`.

🟢 **PASSED** — PlayAlpha created a team. PlayBeta saw PlayAlpha's
name on the invitation. Declining left only PlayAlpha on the captain's
roster. Accepting the next invitation put PlayAlpha first and PlayBeta
second on both clients. The team panels showed both portraits and
the right-hand strips showed only the other player.

🟢 **PASSED** — PlayBeta clicked Follow at (51,64). PlayAlpha walked
from (50,64) to (55,68). Both clients placed PlayBeta at (54,67)
without a separate destination command for PlayBeta. Selecting the
second portrait and clicking Kick cleared PlayBeta's team and Follow
target. PlayAlpha remained captain. PlayBeta stayed at (54,67) when
PlayAlpha returned to (50,64).

🟢 **PASSED** — PlayBeta clicked Join and selected PlayAlpha. The
captain saw PlayBeta's name and accepted. Both rosters matched again.
Exit removed only PlayBeta. Declining a subsequent application left
the rosters unchanged. After accepting another application, PlayAlpha
clicked Dismiss with both members present. Both rosters cleared.

🟢 **PASSED** — After walking back and reconnecting, both characters
were solo at their starting tiles with no pending prompt or Follow
target. Database checks confirmed the original positions, balances
and equipped sword.

## Automatic recruitment and map changes (December 20, 2026)

Two muted Windows clients used the isolated original MsgServer.
The harness simulated focus for team panel clicks and moved the
pointer over the portrait strip for location requests. Snapshots
recorded both rosters, visible peers, server coordinates and sample
ages in `private-validation/server-lab/team33`.

🟢 **PASSED** — With Auto Invite off, PlayBeta checked Auto Join.
PlayAlpha received a named application. PlayBeta remained solo until
PlayAlpha accepted. After leaving and disabling Auto Join, PlayBeta
received a named invitation when PlayAlpha checked Auto Invite.
Accepting restored both rosters. Both clients showed Auto Invite
enabled after joining and disabled after the captain turned it off.

🟢 **PASSED** — On map 1038, PlayAlpha walked to (74,76) while
PlayBeta stayed at (51,64). Both peers left actor view, the portraits
dimmed and PlayBeta received the captain's tile. Hovering over the
distant portraits returned the correct opposite tiles. In Market,
PlayBeta at (120,217) saw the gold captain star while PlayAlpha
walked out of sight. The captain sample advanced from (140,217)
to the final (144,217). Portrait lookups returned both final tiles.

🟢 **PASSED** — Temporary type 1003 travel tasks moved the captain
first and the member second between 1038 and Market (1036), then
back. Both rosters persisted. Each transfer cleared the moving
client's location samples. The player who stayed behind retained
aging samples and received no new cross-map position. The Market
capture showed no captain star with the last sample over ten seconds
old. On reunion both players saw each other again. Dismissal cleared
both rosters. Both characters returned to their original tiles and
the temporary travel tasks and NPCs were removed.

## Five-player formation, recruitment and portal checks

The private Windows harness kept the clients logically focused and used
scripted session actions, UI clicks and the normal movement planner against
the isolated original server. The lab staged positions while disconnected.

🟢 **PASSED** — After a decline, Auto Join and Auto Invite each stayed
quiet through the 30-second scan. Relative to the first observed prompt,
Auto Join was still clear at 58.7 seconds and prompted again by 60.7 seconds.
Auto Invite was clear at 59.0 seconds and prompted again by 60.9 seconds.
These are sampled observations. The session regression checks the exact
30-second scan and 60-second per-target retry boundaries in both modes
with two candidates becoming eligible at different times.

🟢 **PASSED** — All five clients on map 1038 agreed on roster order.
Captain and member captures showed five team panel portraits and four
side portraits. With Follow enabled through each member's panel, the
captain stopped at (56,69). Members held (55,68), (56,67), (56,66) and
(60,69) in roster order, one through four tiles away by Chebyshev distance.
Dismissal cleared all five rosters and all four Follow targets.

🟢 **PASSED** — PlayAlpha and PlayBeta started near the Twin City entrance
at (407,394) and (408,394). Each walked toward (401,387) on 1002 and
arrived at (51,70) on 1004. Each walked toward (51,73) and returned to
(403,394) on 1002. The captain went first in both directions. Both rosters
persisted while split and after each reunion. Dismissal cleared both rosters.
After logout the database showed both return tiles. The lab restored the
original positions on 1038 and removed the three temporary characters
and accounts used for the formation.

## Recruitment order and a second portal route

🟢 **PASSED** — In the Rust session regression, six actors appeared in
shuffled ID order. Auto Join and Auto Invite each skipped the captain of
a full team, sent requests to the first four eligible players in visibility
order, then selected the remaining player at 30 seconds while the first
four were on cooldown. This checks outgoing request order before server
processing. The entity regression covers flag changes, spawn refreshes,
culling, explicit removal, re-entry and scene reset.

🟢 **PASSED** — In a second two-client run on the isolated original server,
the lab staged the disconnected players at (389,394) and (390,394) on
1002. Both traversed the entrance at (382,387) to (37,31) on 1006 and
returned via (41,31) to (386,391) on 1002. Both rosters persisted and
cleared on dismissal. The database recorded both return positions before
the lab restored the original tiles on 1038.

**Follow stopped in both directions.** The member enabled Follow through
the panel before each departure. When the captain changed maps, the member
stayed at (386,389) outbound and (39,31) on return with Follow cleared.
Each crossing required a separate movement command for the member. This
matches the Rust client's lost-target handling.

## Follow at the portal entrance

**Current behavior.** At the owner's request, Team Follow stops before
the entrance and its eight neighboring cells. The client checks the actual
planned route, including intermediate cells, and sends only the safe steps.
When the next step would enter the trigger area, Follow clears and movement
stops. Manual movement can still use the portal. This is a deliberate
change from the earlier behavior.

🟢 **PASSED** — Two private Windows clients repeated the setup below
against the isolated original server. With the captain stationary,
PlayBeta stayed at (403,388). When PlayAlpha stepped toward (401,388)
as PlayBeta enabled Follow, only PlayAlpha crossed to 1004. PlayBeta
crossed manually, enabled Follow again and followed to (51,67) behind
PlayAlpha at (51,66).

🟢 **PASSED** — On 1004 with PlayAlpha at (51,71), PlayBeta followed
from (54,73) to (53,73) and stopped before the trigger area around
(51,73). In a separate approach with Follow already active, PlayAlpha
returned to 1002 while PlayBeta stopped at (51,71). A manual move
reunited them at (403,394). Both rosters persisted until dismissal.

🟢 **PASSED** — On the second route, PlayAlpha crossed from 1002 to
1006 through (382,387). PlayBeta enabled Follow in the same scripted
step and stayed on 1002 at (384,388). A manual move crossed the portal.

On 1006, a manual route from (37,31) toward (41,29) triggered the return
portal at (41,31) along the way. After re-entry, PlayAlpha approached
(41,29) via (39,29). With PlayAlpha there, PlayBeta enabled Follow at
(37,31), walked to (39,31) and stopped outside the trigger area. When
PlayAlpha crossed and PlayBeta enabled Follow again, PlayBeta stayed at
(39,31). Only a manual move brought PlayBeta back to (386,391) on 1002.
Both players kept their roster until dismissal.

### Earlier behavior before the Follow change

Two private Windows clients tested entrance (401,387) on 1002 against
the isolated original server. After staging both disconnected players
nearby, the harness used the normal movement planner and the team panel.
PlayAlpha stood at (401,389) and PlayBeta at (403,388). Both started
outside the nine-cell entrance area.

With PlayAlpha stationary, enabling Follow alone took
PlayBeta to (51,70) on 1004. Follow cleared and both rosters persisted.
PlayBeta walked back through (51,73) and returned to the starting setup.

In the same scripted step, PlayAlpha moved toward
(401,388) and PlayBeta enabled Follow. Both reached (51,70) on 1004
with Follow still active. Only PlayAlpha received a movement command
to (51,66). PlayBeta followed to (51,67) without another click.

🟢 **PASSED** — On the return walk toward (51,73), PlayAlpha crossed to
1002. PlayBeta stopped at (51,71), outside the entrance area, and Follow
cleared. A separate move brought PlayBeta through. Both retained the team
until dismissal. The lab verified the saved return tiles at (403,394)
and restored both players to 1038 after logout.

## Additional Twin City round trips

🟢 **PASSED** — Before the Follow change, two clients used ordinary
movement with Follow off. The lab staged the disconnected players near
each entrance. Both clients kept the team through each round trip and
cleared it on dismissal. The server saved both return tiles after logout.

| 1002 entrance index and tile | Destination and arrival | Return entrance | Arrival on 1002 |
| --- | --- | --- | --- |
| 7 (963,557) | 1011 (11,376) | (5,376) | (958,555) |
| 8 (223,196) | 1015 (1010,710) | (1018,710) | (232,190) |
| 9 (555,964) | 1020 (381,21) | (376,8) | (555,957) |

On the first approach to entrance 8, PlayBeta stopped at (225,194).
Repeating the move completed the transfer. The cause was not established.
A later manual run from (233,190) with PlayAlpha stationary crossed
on the first move. The earlier simultaneous approach remains a separate case.

### Follow checks on the remaining three routes

🟢 **PASSED** — Private Windows clients on the isolated original server
enabled Follow before the captain moved. The captain crossed alone in
each direction. The members stopped outside the entrance area, cleared
Follow and retained their rosters. Coordinates below are observed stops,
not required formation destinations.

| Destination from 1002 | Member stops on 1002 | Member stop on return approach |
| --- | --- | --- |
| 1011 | (961,555), (960,556), (959,556), (958,556) | (7,376) |
| 1015 | (225,194) | (1016,710) |
| 1020 | (556,962) | (377,10) |

For 1011 all four members followed in one five-player outbound run.
The captain returned to them. A separate two-player run covered the
reverse approach. On 1015 and 1020 the member crossed manually to rejoin
the captain and re-enabled Follow before the return walk. Manual return
worked on all three routes. The lab removed the three temporary accounts
and characters and restored the two regular test players after logout.

## Live recruitment with two eligible players

🟢 **PASSED** — Three private Windows clients connected to the isolated
original server on map 1038. PlayAlpha stayed at (50,64). LabCedar
(higher ID) entered view at (52,64) before PlayBeta (lower ID) at
(51,64). The harness enabled Auto Invite with both players solo and
Auto Join with each leading a separate one-person team. It logged the
candidate list and each successful 1023 send in the worker.

| Scan | First target | Second target |
| --- | --- | --- |
| Auto Invite (4) | LabCedar | PlayBeta |
| Auto Join (1) | LabCedar | PlayBeta |
| Auto Invite after re-entry | PlayBeta | LabCedar |
| Auto Join after re-entry | PlayBeta | LabCedar |

Between runs LabCedar walked to (74,76) and back to (52,64) while
PlayBeta stayed visible. Both recipients displayed the corresponding
invitation or application on every scan. The table records client send
order. Prompt display timing and server processing order were not measured.
The harness declined the prompts, dismissed the teams and disabled both
switches. After logout the lab removed the temporary character and account.

## Live recruitment with five eligible players

Six private Windows clients ran against the isolated original server on
1038. The lab staged four temporary players while disconnected. PlayAlpha
saw LabFir, LabElm, LabDune, LabCedar and PlayBeta in that order, from
highest ID to lowest. The worker logged each scan and successful 1023
send. Recipient snapshots confirmed the prompts.

🟢 **PASSED** — Auto Invite sent four invitations on the first scan.
LabFir, LabElm and LabDune accepted. LabCedar declined. With one slot
left, the second scan invited only PlayBeta. A third scan retried LabCedar
before PlayBeta accepted. All five members then showed the same full
roster. LabCedar still had an invitation. Clicking accept cleared it and
left LabCedar solo. The five members' rosters stayed unchanged. This
observes the outcome without identifying where the late acceptance stopped.

🟢 **PASSED** — After dismissal, the five candidates each created a team.
PlayAlpha enabled Auto Join. The first scan applied to the first four
captains and the second applied only to PlayBeta. The next two scans
repeated that sequence. Each captain saw an application from PlayAlpha.

All six clients ended with empty rosters, no prompts and both automatic
switches off. The lab removed the four temporary characters and accounts
after logout and verified the original players' tiles, balances and sword.

## Follow, death and shared rewards

Two disposable Rust clients used the supplied server, scripted session
commands and the team panel's Follow button. The lab staged positions
offline, added temporary travel NPCs and placed one Pheasant on map 1038.

🟢 **PASSED** — The captain travelled by NPC from 1038 to 1036. The member
stayed at (51,64) on 1038. Both kept the team. Follow cleared and stayed
off when the captain returned. After re-enabling Follow, a clean captain
logout cleared the member's roster and Follow at (54,67). This check did
not simulate network loss.

🟢 **PASSED** — The first death left the captain's team row at 3/93 HP
on the member's client. The server's 1022 interaction kind 14 identifies
the victim at +12. The original client handles the death at 0x4be685 and
draws teammate HP at 0x4d96da. The rewrite now sets that victim's team HP
to zero on confirmed death and still accepts subsequent 1017 updates.
This is a synchronization fix. Exact native row timing remains unverified.
On repeat both clients showed zero. The member followed the visible ghost
from (73,75) to (63,70) and both retained the roster.

🟢 **PASSED** — With both characters at level 1 and survival stats raised,
the first Pheasant kill awarded 57 XP to the attacker and 1 to the idle
member. This sample does not establish a general XP formula.
With the captain staged at level 12 for repeat loot checks, the member's
pickup attempts left item 561004 and silver on the ground while each
permission was closed. After the captain opened each permission, the
member received the item and gained 125 silver (100 to 225). The server
saved both collected items (490004 and 561004), 225 silver and 8 XP at
logout. The lab removed the temporary fixtures and verified the original
players' positions, HP, balances and equipped sword.

## Abrupt exit, city revival and five-player rewards

The follow-up session used five temporary accounts on the isolated server.
The Rust clients used the team panel for Follow and the normal city revive
button. The harness scripted invitations, movement, attacks and pickups.

🟢 **PASSED** — Force-closing the captain's process during Follow left the
member at (60,67) with an empty roster and Follow off. A fresh login at
(59,66) left both players solo. This covers abrupt process exit and manual
login. The separate silent interruption test is described below.

🟢 **PASSED** — After forming the team again, the member followed the
captain to the Pheasant and retained Follow while the captain was a ghost.
City revival took the captain to 6001 (30,76). The member stayed on 1038
at (73,75) with Follow off. Both kept the roster and showed 93 captain HP.

🟢 **PASSED** — All five clients agreed on the roster across six Pheasant
kills. The lab raised survival and attack stats and staged two members at
levels 12 and 30. Both gained 1 XP per kill. The level 1 captain gained
57 XP on the first kill. A level 1 member at (50,64) gained 1 XP there
and again on the second kill, then none at (50,112) on the third.

For the last three kills a member attacked from (74,76). The captain
gained 1 XP each time. The distant member's observed results were

| Member tile | Dead Pheasant tile | Absolute X and Y gaps from Pheasant | Member XP |
| --- | --- | --- | --- |
| (62,108) | (73,76) | 11, 32 | 2 → 3 |
| (62,109) | (75,77) | 13, 32 | 3 → 4 |
| (62,109) | (75,75) | 13, 34 | 4 → 4 |

The last two kills kept both players fixed. The results suggest the
monster's position matters. The two-player repeat below checks the
33-tile gap. These samples do not establish a universal XP formula.

🟢 **PASSED** — With pickup open, three members collected separate silver
drops worth 78, 51 and 73. The other two balances stayed at 100. Items
430004 and 561004 each went to a single collector. Saved XP, balances and
bags matched the final snapshots. After logout the lab removed the five
accounts, characters, earned items, proficiency rows and temporary spawn.
The original pair's tiles, HP, balances and equipped sword were unchanged.

## Same-map revival and XP boundary

🟢 **PASSED** — The lab staged a one-day blessing on a disposable captain
while logged out. On the frozen server, REA 7.2.0 shows that 0x453fd5
converts the packed YYMMDDHH expiry and 0x4540c6 computes remaining time.
The captain received attribute 18 with 83,457 seconds. After death the
member followed the ghost. Revive Here restored 93 HP at (50,64) on 1038.
The member at (51,65) saw the captain revive and the team row returned
to 93 HP. Without another Follow click, the member moved to (51,74)
when the captain moved to (52,75).

🟢 **PASSED** — After turning Follow off, the same level 1 captain stood
at (51,106). The level 1 member at (51,74) killed a Pheasant at (51,73)
and earned 57 XP. The captain stayed at 0 XP despite being 32 tiles from
the attacker. On the next kill the captain at (60,107) gained 1 XP from
a Pheasant at (74,75). This supports an inclusive 32-tile Y limit measured
from the monster for these kills. The server awarded all XP.

## Connection loss during Follow

An eight-second pause of the loopback bridge ended with both clients
reporting a closed connection. The cause of the close was not isolated.
Both freshly logged-in characters were solo. We reformed the team and
enabled Follow again before testing the server with the bridge left active.

🟢 **PASSED** — After a three-second server pause, the captain moved
to (56,69) and the member followed to (55,68) in the existing sessions.
During a separate 78-second server pause both clients reported
`Server response timed out` before the server resumed. The database
retained both positions and XP totals of 1 and 114. Fresh logins restored
these values with empty rosters and Follow off.

🟢 **PASSED** — Both clients required a new sign-in after the timeout.
This matches the [original disconnect flow](online-client.md#disconnects-during-play).
In `session/connection.rs` the world packet deadline is
60 seconds. The one-time retry for interrupted initial admission excludes
established sessions. In `app/network.rs` a failed session resets online
state and returns to login.

## Verification limits

The headless world UI check uses a saved snapshot with temporary equipment
and member rows. It sends no packets. Session tests inspect outbound queues
and inject responses. The live item checks above cover one bag weapon.
The live ordering checks cover two and five eligible targets. Ordinary
travel and the Follow guard were tested in both directions on all five
entrances listed in the 1002 DMap. The live clients were the Rust rewrite.
The original client's movement-state conditions were checked statically.
