use super::Snapshot;

// Market 1550 uses task pages for equipped items, separate from 1027 at NPC 35.
const MAIN: &str = "It is against the law that the world is in turmoil, and evil is in the hands of evil spirits. If there is nothing but skill inthe air, but it is not for the people of the land, it is I who will help the heroes of the roads to punish the evils and fightthe evils.Lee Jing has come here for a purpose. All you need is a holeless device and twelve dragons, and you will be able to produce foryou the best.";
const FIRST: &str = "Which of your equipment do you need to re-manufacturing?";
const SECOND: &str = "It's hard to dig a hole in a piece of equipment, but it's hard to use steel.It's possible to drill, but it's impossible to guarantee a second success. But even if it fails, the steel is strong.The drills will also become the most rare seven-star diamond in the world, if they can be assembled. 7 One, I will.It opens a second hole in the gear!";
const SEVEN: &str = "The seven stars are the first in the world. 7 One of them, and it'll bring a hole.One more hole in the gear, one more shot. Please wait a minute. I'll get to work.What kind of equipment do you want to open?";

pub(super) fn describe(page: &mut Snapshot) {
    let prompt = page.text.replace('~', " ");
    let text = match prompt.trim() {
        MAIN => {
            "I can add sockets to equipment you are wearing. Repair it fully first. A first socket costs 12 DragonBalls."
        }
        FIRST => {
            "Choose the equipped item to socket. The service costs 12 DragonBalls and may take effect immediately."
        }
        SECOND => {
            "A single drill can fail. Seven star drills guarantee a second socket on eligible equipment."
        }
        SEVEN => {
            "Choose the equipped item for a second socket. This uses seven star drills and may take effect immediately."
        }
        "You need 12 dragonballs for the exercise, and you'll come to me when everything's ready." => {
            "You need 12 DragonBalls to add the first socket."
        }
        "You must repair your equipment and come back to me to help you build it." => {
            "Repair the item fully before adding a socket."
        }
        "Only equipment without holes in itself can be made. When everything is ready, come to me." => {
            "This item already has a socket."
        }
        "Master, you've got two holes in your equipment. You can't open any more holes. Please change another one." => {
            "This item already has two sockets."
        }
        "You can only open a second hole if you're able to open a hole." => {
            "Add the first socket before choosing this service."
        }
        _ => return,
    };
    page.text = text.into();
    for (_, option) in &mut page.options {
        *option = match option.replace('~', " ").trim() {
            "I'm gonna put a hole in the gear." => "First socket",
            "I'm gonna put a second hole in the gear." => "Second socket",
            "How do you get to build the equipment?" => "Requirements",
            "Use 1 A gold steel drill open." => "One drill (can fail)",
            "Use 7 A seven-star diamond drill opens a hole." => "Seven star drills",
            "Head ornaments." => "Headgear",
            "The neck ornament." => "Necklace or bag",
            "Wrist accessories." => "Ring or bracelet",
            "Shields" => "Shield",
            "Clothes." => "Armor",
            "Boots." => "Boots",
            "All right, we'll come and see you later."
            | "I'll think about it."
            | "See you soon." => "Cancel",
            _ => continue,
        }
        .into();
    }
}

#[test]
fn socket_pages_keep_the_server_selection_and_price() {
    for (text, cost) in [(FIRST, "12 DragonBalls"), (SEVEN, "seven star drills")] {
        let mut page = Snapshot {
            text: text.into(),
            options: vec![(5, "Boots.".into()), (255, "I'll~think~about~it.".into())],
            ..Default::default()
        };
        describe(&mut page);
        assert!(page.text.contains(cost));
        assert_eq!(page.options, [(5, "Boots".into()), (255, "Cancel".into())]);
    }
}
