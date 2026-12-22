use super::*;
/// Deliberately fixed to the separate creation-ui-03 disposable account/ports.
/// Never accepts the owner's normal server endpoint or character identity.
pub fn item_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("lab-item-probe <repo> <new-private-report> <shop|equipment|attributes|warehouse|items|actions> (disposable RustAuditArcher fixture only)".into());
    }
    let (root, output) = paths(&args[..2])?;
    let phase = args[2].to_str().ok_or("Invalid probe phase")?;
    if ![
        "shop",
        "equipment",
        "attributes",
        "warehouse",
        "items",
        "actions",
    ]
    .contains(&phase)
    {
        return Err("Unknown item probe phase".into());
    }
    let (session, _world) = enter_world(
        &root,
        "127.0.0.1:39958".parse()?,
        "127.0.0.1:35816".parse()?,
    )?;
    session.world_ready();
    let wait=|predicate:&dyn Fn(&sandbox_net::state::Snapshot)->bool|->Result<sandbox_net::state::Snapshot> {
        let deadline=Instant::now()+Duration::from_secs(10);
        loop {
            for event in session.events.try_iter() {if let Event::Failed(error)=event {return Err(error.into());}}
            if let Some(s)=session.status(None) && predicate(&s) {return Ok(s);}
            if Instant::now()>=deadline {let details=session.status(None).map(|s|(s.attributes,s.messages,s.items.iter().map(|i|(i.identity,i.kind,i.slot)).collect::<Vec<_>>(),s.ground));return Err(format!("Disposable native transaction response timed out; movement: {:?}; last state: {details:?}",session.movement().map(|m|m.location)).into());}
            thread::sleep(Duration::from_millis(20));
        }
    };
    let before = wait(&|_| true)?;
    if before.character.identity != 4983956 || before.character.name != "RustAuditArcher" {
        return Err(
            "Refusing to mutate anything except the disposable RustAuditArcher fixture".into(),
        );
    }
    if phase == "actions" {
        let origin = session
            .movement()
            .ok_or("Missing disposable actor")?
            .location;
        let mut accepted = Vec::new();
        for action in sandbox_net::social::Social::ALL {
            session.social(action)?;
            let echoed = wait_motion(&session, |m| m.social_echo == Some(action.id()))?;
            if [echoed.location.x, echoed.location.y] != [origin.x, origin.y]
                || echoed.location.map != origin.map
            {
                return Err("Social action changed fixture position".into());
            }
            accepted.push(action.id());
            thread::sleep(Duration::from_millis(150));
        }
        let after = session.status(None).ok_or("Missing fixture read-back")?;
        if before
            .items
            .iter()
            .map(|i| i.raw)
            .ne(after.items.iter().map(|i| i.raw))
        {
            return Err("Social probe changed fixture items".into());
        }
        serde_json::to_writer_pretty(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?,
            &json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"identity":4983956,"phase":"actions","serverEchoes":accepted,"movementSent":false,"inventoryUnchanged":true,"beforeAttributes":before.attributes,"afterAttributes":after.attributes}),
        )?;
        println!(
            "All ten social actions acknowledged by the native server; position and items unchanged"
        );
        return Ok(());
    }
    if phase == "attributes" {
        let strength = *before
            .attributes
            .get(&16)
            .ok_or("Missing fixture strength")?;
        let points = *before
            .attributes
            .get(&11)
            .ok_or("Missing fixture free points")?;
        session.allocate(before.revision, [1, 0, 0, 0])?;
        thread::sleep(Duration::from_secs(1));
        let live = session
            .status(None)
            .ok_or("Missing live allocation state")?;
        let notified = live.attributes.get(&16) == Some(&(strength + 1))
            && live.attributes.get(&11) == Some(&(points - 1));
        drop(session);
        let (rejoined, _) = enter_world(
            &root,
            "127.0.0.1:39958".parse()?,
            "127.0.0.1:35816".parse()?,
        )?;
        let after = rejoined
            .status(None)
            .ok_or("Missing allocation read-back state")?;
        if after.character.identity != 4983956
            || after.attributes.get(&16) != Some(&(strength + 1))
            || after.attributes.get(&11) != Some(&(points - 1))
        {
            return Err("Native allocation failed fresh-admission read-back".into());
        }
        serde_json::to_writer_pretty(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?,
            &json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"phase":phase,"identity":4983956,"notificationObserved":notified,"freshAdmissionReadBack":true,"beforeAttributes":before.attributes,"afterAttributes":after.attributes}),
        )?;
        println!(
            "Disposable native attribute allocation verified by fresh admission; update notification={notified}"
        );
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    while session.npcs(None).is_none_or(|s| s.npcs.is_empty()) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    let mut checks = Vec::new();
    match phase {
        "items" => {
            let health = *before.attributes.get(&0).ok_or("Missing health")?;
            session.shop_request(before.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let id = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing medicine")?
                .identity;
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.item_request(current.revision, id, 4, 0)?;
            wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.attributes.get(&0).copied().unwrap_or(0) > health
            })?;
            checks.push(json!({"medicineConsumed":id,"healthBefore":health}));
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.shop_request(current.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let id = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing drop fixture")?
                .identity;
            let m = session.movement().ok_or("Missing drop position")?;
            let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
            let map = crate::map::Map::load(&mut assets, m.location.map)?;
            let npcs = session.npcs(None).ok_or("Missing NPC state")?;
            let origin = [m.location.x, m.location.y];
            let target = sandbox_net::items::drop_tile(origin, |p| {
                p != origin
                    && map.walkable([i32::from(p[0]), i32::from(p[1])])
                    && !npcs.npcs.iter().any(|n| [n.x, n.y] == p)
            })
            .ok_or("No valid native drop tile near fixture")?;
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.item_request(
                current.revision,
                id,
                3,
                sandbox_net::items::drop_position(target[0], target[1]),
            )?;
            let dropped = wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.ground
                        .iter()
                        .any(|i| i.kind == 1000000 && [i.x, i.y] == target)
            })?;
            let drop_target = dropped
                .ground
                .iter()
                .find(|i| i.kind == 1000000 && [i.x, i.y] == target)
                .ok_or("Missing dropped floor item")?
                .target();
            let floor = drop_target.identity;
            let m = session.movement().ok_or("Missing pickup movement")?;
            session.plan(sandbox_net::movement::Plan::Route {
                epoch: m.epoch,
                from: [m.location.x, m.location.y],
                cells: vec![target],
                running: false,
                durations: [Duration::from_millis(600).into(); 4],
            })?;
            thread::sleep(Duration::from_millis(1200));
            session.pickup(drop_target)?;
            wait(&|s| {
                !s.ground.iter().any(|i| i.identity == floor)
                    && s.items.iter().any(|i| i.kind == 1000000 && i.slot == 0)
            })?;
            checks.push(json!({"droppedItem":id,"groundIdentity":floor,"pickedUpAgain":true}));
        }
        "shop" => {
            session.shop_request(before.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let item = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing purchase")?;
            let id = item.identity;
            checks.push(json!({"purchaseItem":id,"silverBefore":before.attributes.get(&4),"silverAfter":bought.attributes.get(&4)}));
            thread::sleep(Duration::from_millis(600));
            let latest = wait(&|_| true)?;
            session.shop_request(latest.revision, 3, id, true)?;
            wait(&|s| !s.items.iter().any(|i| i.identity == id))?;
            checks.push(json!({"saleRemovedItem":id}));
        }
        "equipment" => {
            if !before.items.iter().any(|i| i.kind == 500005 && i.slot == 0) {
                session.shop_request(before.revision, 5, 500005, false)?;
                wait(&|s| s.items.iter().any(|i| i.kind == 500005 && i.slot == 0))?;
                thread::sleep(Duration::from_millis(600));
            }
            let before = wait(&|_| true)?;
            let item = before
                .items
                .iter()
                .find(|i| i.kind == 500005 && i.slot == 0)
                .ok_or("Seed the disposable level-one bow first")?;
            let id = item.identity;
            session.item_request(before.revision, id, 4, 4)?;
            wait(&|s| s.items.iter().any(|i| i.identity == id && i.slot == 4))?;
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.item_request(s.revision, id, 6, 4)?;
            wait(&|s| s.items.iter().any(|i| i.identity == id && i.slot == 0))?;
            checks.push(json!({"equippedThenUnequipped":id}));
        }
        "attributes" => {
            let strength = before
                .attributes
                .get(&16)
                .copied()
                .ok_or("Missing strength")?;
            let points = before
                .attributes
                .get(&11)
                .copied()
                .ok_or("Missing free points")?;
            session.allocate(before.revision, [1, 0, 0, 0])?;
            wait(&|s| {
                s.attributes.get(&16) == Some(&(strength + 1))
                    && s.attributes.get(&11) == Some(&(points - 1))
            })?;
            checks.push(json!({"strengthAdded":1,"freePointsSpent":1}));
        }
        "warehouse" => {
            session.warehouse_request(8, 0, 0, None)?;
            let s = wait(&|s| s.warehouse.as_ref().is_some_and(|w| w.npc == 8 && w.ready))?;
            let id = s
                .items
                .iter()
                .find(|i| i.kind == 500005 && i.slot == 0)
                .ok_or("Missing disposable bow")?
                .identity;
            checks.push(
                json!({"initialWarehousePacketBytes":s.warehouse.as_ref().map(|w|w.raw.len())}),
            );
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.warehouse_request(8, 1, id, Some(s.revision))?;
            let s = wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.warehouse
                        .as_ref()
                        .is_some_and(|w| w.items.iter().any(|i| i.identity == id))
            })?;
            checks.push(json!({"depositPacketBytes":s.warehouse.as_ref().map(|w|w.raw.len())}));
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.warehouse_request(8, 2, id, Some(s.revision))?;
            wait(&|s| {
                s.items.iter().any(|i| i.identity == id && i.slot == 0)
                    && s.warehouse
                        .as_ref()
                        .is_some_and(|w| !w.items.iter().any(|i| i.identity == id))
            })?;
            checks.push(json!({"storedThenWithdrawn":id}));
            let start = wait(&|s| s.warehouse.as_ref().and_then(|w| w.balance).is_some())?;
            let savings = start
                .warehouse
                .as_ref()
                .and_then(|w| w.balance)
                .ok_or("Missing savings")?;
            let silver = *start.attributes.get(&4).ok_or("Missing silver")?;
            thread::sleep(Duration::from_millis(600));
            session.warehouse_money(8, 100, false)?;
            wait(&|s| {
                s.warehouse.as_ref().and_then(|w| w.balance) == Some(savings + 100)
                    && s.attributes.get(&4) == Some(&(silver - 100))
            })?;
            thread::sleep(Duration::from_millis(600));
            session.warehouse_money(8, 100, true)?;
            wait(&|s| {
                s.warehouse.as_ref().and_then(|w| w.balance) == Some(savings)
                    && s.attributes.get(&4) == Some(&silver)
            })?;
            checks.push(json!({"silverDepositedThenWithdrawn":100,"savingsRestored":savings}));
        }
        _ => unreachable!(),
    }
    let after = wait(&|_| true)?;
    let report = json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"character":after.character.name,"identity":after.character.identity,"phase":phase,"checks":checks,"beforeAttributes":before.attributes,"afterAttributes":after.attributes,"itemCount":after.items.len()});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    println!("Disposable native {phase} transaction verified");
    Ok(())
}
pub(super) fn check_interactions(session: &Session) -> Result<()> {
    session.contact(968)?;
    let page = wait_dialog(session)?;
    if page.text != "Hello~traveler" || page.input.as_ref().map(|i| i.1) != Some(12) {
        return Err("NPC page assembly mismatch".into());
    }
    if session.answer(page.revision, 8, "").is_ok() {
        return Err("Unoffered choice was accepted".into());
    }
    let state = session.movement().ok_or("Missing dialog movement state")?;
    session.plan(sandbox_net::movement::Plan::Route {
        epoch: state.epoch,
        from: state.destination(),
        cells: vec![[433, 378]],
        running: false,
        durations: [Duration::from_millis(50).into(); 4],
    })?;
    wait_motion(session, |s| s.sent == 7)?;
    session.answer(page.revision, 7, "sample")?;
    if session.answer(page.revision, 7, "sample").is_ok() {
        return Err("Duplicate NPC choice was accepted".into());
    }
    let page = wait_dialog(session)?;
    if page.text != "Next page" {
        return Err("NPC next page mismatch".into());
    }
    session.answer(page.revision, 255, "")?;
    session.portal([433, 378])?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        match session.events.recv_timeout(Duration::from_millis(50)) {
            Ok(Event::World(world)) => {
                if world.location.map != 1006
                    || world.location.x != 20
                    || world.location.y != 21
                    || world.items.len() != 2
                {
                    return Err("Map transfer lost server location/equipment".into());
                }
                let snapshot = session.movement().ok_or("Missing transferred movement")?;
                if snapshot.epoch != 2
                    || snapshot.step.is_some()
                    || !session.npcs(None).unwrap().npcs.is_empty()
                    || session.dialog().visible
                {
                    return Err("Old map state survived transfer".into());
                }
                if session.plan(sandbox_net::movement::Plan::Route {
                    epoch: snapshot.epoch,
                    from: [20, 21],
                    cells: vec![[21, 21]],
                    running: false,
                    durations: [Duration::from_millis(500).into(); 4],
                })? {
                    return Err("Movement started before map assets were ready".into());
                }
                session.world_ready();
                return Ok(());
            }
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    Err("Synthetic portal transfer timed out".into())
}
