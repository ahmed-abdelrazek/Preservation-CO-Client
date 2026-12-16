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
server updates. The worker uses visible player IDs in stable ID order.
Original candidate ordering and all map restrictions remain unverified.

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

## Verification limits

The headless world UI check uses a saved snapshot with temporary equipment
and member rows. It sends no packets. Session tests inspect outbound queues
and inject responses. Live movement, equipment and multi-client exchanges
still need comparison.
