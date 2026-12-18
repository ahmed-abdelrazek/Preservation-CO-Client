# Movement and sound

Online now supports local player walking/running and jumping through the native
game connection. The network worker owns real-time step scheduling; redraws only
sample its presentation. Left-click selects a path, holding/moving changes the
goal, `/` switches walk/run, Ctrl+left-click queues a jump and Space stops future
steps. The current step finishes because its packet is already sent. Focus loss
and exit dialogs also cancel planned movement. Shift turn-in-place remains
offline-only. See [online scope and verification](online-client.md).

Online paths use the existing collision planner and authored foot durations,
with a 256-cell bound. Jump validation/arc uses the existing limits below. Server
correction 108 snaps to the supplied coordinates, clears the old plan/progress,
invalidates stale input and sends acknowledgement 138. Own jump echoes confirm
the sent jump rather than playing it twice. Same-map relocations are applied;
different-map transfer remains an explicit disconnect/reconnect limitation.
There is no silent fallback to offline movement after an error. Native position
round trips are verified; native speed calibration and interactive comparisons
remain separate. NPC interaction, combat, portals and other moving actors are
still pending.

In the world, scroll up to magnify the scene around the character and scroll
down to return to the original 100% view. Each wheel notch adds 10 percentage
points, up to 250%; fractional touchpad input is supported. Zoom never goes
below 100%. The title displays the current percentage. The HUD, minimap, cursor
and dialogs keep their normal sizes. Walk/run and jump targets use the inverse
zoom transform; simulation speed and animation timing are unchanged. Wheel
zoom is inactive on frontend pages, while unfocused or while a modal is open.

### Screen Movement and wheel routing, December 18

Rechecked Conquer.exe and MsgServer.exe against the hashes in
[PK and chat](pk-chat.md). Docker REA 7.2.0 resolves the two calls to
Conquer 0x481933 at 0x469676 and 0x4c0cf8. The former is in the frame
routine 0x469599. It tests the high bit of GetKeyboardState byte 0x12
(VK_MENU, Alt) and the flag at 0x56c610. Both must be active for the third
argument to enable edge movement. The other call sets that argument to zero.
The [Check46 control](world-ui.md) posts 0x464 with selector 0x1e via
0x437cdc. The handler at 0x46ba10 stores the flag and calls 0x48192a
when disabled to zero both offsets. Releasing Alt alone holds the view.
This is local camera and window input. MsgServer receives no camera request.

The camera accumulates offsets at +0x58 and +0x5c. Within 120 pixels
of an edge, speed is six minus the integer distance divided by 20.
The bottom edge uses height minus 50 as its reference and truncates
division toward zero even below that line. The clamped range at default
scale is ±356 horizontally and −172 to +192 vertically, before ordinary
map bounds and camera shake. The limits use 0x55f440 (256) divided by
the scale from 0x4823c8. The initializer at 0x480868 writes 100 to +0x218
and passes 256 to 0x4823dc for +0x20c.

The rewrite keeps wheel magnification independent of this native scale.
It uses the same 38 Hz recording estimate as the chat notice pulse and
retains fractional displacement between draws. A redraw advances up to
100 ms and skips gaps over one second. These timing choices and the
guards for focus, pointer capture, modals and transfer are local policies.
Wheel events go to the NPC page or Help first. The minimap, HUD and
outside-window coordinates block scene zoom and movement picking.
Tests cover band boundaries, both limits, suspension and matching travel
at 30, 38, 60, 144 and 240 FPS. Exact native elapsed speed remains open.

The hidden offline Windows check in private-validation/pan-gpu-18
captured six GPU frames on map 1002 at 1366×768. A wheel notch over
the minimap body, its expand button or outside the viewport left zoom
at 100%. Over open ground it reached 110%. At (1,1) with Screen Movement
enabled, a 50 ms update without Alt left the camera centered. Holding
Alt produced a rounded offset of (−11,−11). Releasing Alt, losing focus
and regaining focus preserved the offset. Disabling Screen Movement
returned it to zero. This used programmatic events and the minimap
pass without a full HUD or server connection.

The skeleton uses the main client's left/right step actions: walk 110/111,
run 120/121 and jump 130. Each accepted tile step alternates feet. Motion
selection and Action.dat timing use the same paired-action fallback as the
main client. Movement progress drives each step or jump pose.

Each walking/running step now uses that foot action's authored clip duration.
Fixed simulation steps and interpolated rendering keep movement, held input
and action events independent of redraw frequency. Ctrl+F6 selects a rendering cap
for comparison. See [the timing audit](movement-timing.md) for the evidence,
frame-stall/focus policy and remaining original-client calibration work.

ActionSound.ini selects sounds using the body, weapon family and action.
The equipped weapon tuple takes precedence over the authored 999 tuple.
Missing entries stay silent. Audio is decoded once through Rodio, the same
backend as the main client. Local sounds are centered, at the default 80%
effects volume. Missing files or an unavailable device do not stop the game.

The local foundation was taken from the main client's movement, appearance,
action-sound catalog and native audio code. The shared Rust networking worker
now supplies online movement timing/state without changing that offline path.
No sound files are included in this repository.
