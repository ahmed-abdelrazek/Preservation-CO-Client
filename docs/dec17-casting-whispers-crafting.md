# December 17 cast and inventory checks

The saved REA 7.2.0 evidence matches the local files by SHA-256.
See [Conquer and MsgServer](dec17-multiplayer.md) and
[GameData and transformations](dec16-combat-crafting-quests.md).
Chat.dll has SHA-256
`C7DCBBBA0B676E02B9DABC97D1909013EFBD503DBB9AD6F2444A7C5C70F08DCA`.

## Spell submission

Conquer 0x4c48e8 and 0x4c4c9e check the spell before writing 1022
action 21. MagicType.dat offsets 44 and 120 provide MP and stamina,
68 the range, and 52 plus 136 the client recovery in milliseconds.
MsgServer 0x41e013 independently validates casts. The command queue
is specific to the rewrite. The worker rechecks movement epoch, skill
level, form, resources, dual weapon requirements and the same XP-ready
window before writing. It drops stale requests without starting recovery.
The form is the quotient of lookface divided by 10,000,000
(MsgServer 0x416dd7, Conquer 0x4ea441). Form changes come from the server.

A self XP activation blocked at submission leaves the XP tray available.
An unseen clear and new start between UI updates also resets dismissal.
The [ready timer and active XP clocks](actors-combat.md) remain separate.
No new server timers or transformation-specific skills are inferred.

## Conversations

Chat.dll 0x10006981 and 0x10006b1a pass coordinates to 0x1000932a,
which includes the name and another identifier in manager event 0xd4.
The rewrite retains window position and draft per conversation in the
bounded session list. Switching peers cancels dragging. Incoming whispers
can reorder the list without moving the active window. End removes both
values. This is a local UI choice pending comparison of reopening two
conversations. No change to whisper delivery or server profiles is needed.

## Guild War

The [observed 1109 gate and pole profiles](dec17-multiplayer.md)
on map 1038 share one target check for hover, basic clicks and offensive
actor spells. Both PK and Team permit selection while HP is positive.
Peace and Capture retain NPC interaction. This extends the existing input
policy to spells. Only server results change structure HP. Spell acceptance,
pole capture, alliance permissions and awards need live verification.

## Composition and sockets

The [2036 composition checks](dec16-combat-crafting-quests.md) follow
MsgServer 0x46ad54 and Conquer 0x41b2eb and 0x41b6b4. Recheck the main
item and gems after inventory changes, including 1008 wire 36 suspicious
status and wire 38 lock flags on sacrificial materials. A locked main
item remains eligible. For [1027 sockets](dec16-interactions.md),
Conquer 0x426b84 and 0x426caa check the incoming gem. Removal at
0x426f92 checks the equipment. A changed gear type or socket layout
invalidates the selection. A changed or suspicious loose gem clears
only its slot. Server responses still control ownership and socket state.
These are local and packet-fixture checks. No live inventory was consumed.
