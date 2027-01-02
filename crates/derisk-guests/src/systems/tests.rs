//! Pages of systems that this computer has no program of.

use super::*;

fn systems(states: [State; 3]) -> Systems {
    with([Guest::Android, Guest::Windows, Guest::Ubuntu], states)
}

fn with(guests: [Guest; 3], states: [State; 3]) -> Systems {
    let pages = guests.into_iter().zip(states).map(|(guest, state)| {
        let mut page = GuestModel::new(guest);
        page.status.state = state;
        page
    });
    Systems {
        pages: pages.collect(),
        ..Systems::default()
    }
}

#[test]
fn a_system_in_use_is_shown_first() {
    let shown = |states| systems(states).shown().map(|page| page.guest);
    let new = State::New;
    assert_eq!(shown([new, new, new]), Some(Guest::Android));
    assert_eq!(shown([new, State::Off, new]), Some(Guest::Windows));
    let running = [new, State::Off, State::Running];
    assert_eq!(shown(running), Some(Guest::Ubuntu));
    assert!(Systems::default().shown().is_none());
}

#[test]
fn a_page_stays_once_it_was_used() {
    let mut systems = systems([State::New; 3]);
    systems.shown_mut().unwrap().status.state = State::SettingUp;
    systems.pages[2].status.state = State::Running;
    assert_eq!(systems.shown().unwrap().guest, Guest::Android);
    systems.choose(Guest::Windows);
    assert_eq!(systems.shown().unwrap().guest, Guest::Windows);
    assert!(systems.is_shown(&systems.pages[1]));
}

#[test]
fn a_system_whose_program_does_not_answer_is_left_out() {
    let mut systems = systems([State::New; 3]);
    systems.pages[0].unavailable = Some("It is not here.".into());
    assert_eq!(systems.listed().count(), 2);
    assert_eq!(systems.shown().unwrap().guest, Guest::Windows);
    // Unless someone asked for it, who then reads why.
    systems.choose(Guest::Android);
    assert_eq!(systems.listed().count(), 3);
    assert_eq!(systems.shown().unwrap().guest, Guest::Android);
}

#[test]
fn macoss_page_is_puredarwins_too() {
    let mut systems = systems([State::New; 3]);
    systems.pages[1].guest = Guest::PureDarwin;
    systems.choose(Guest::MacOs);
    assert_eq!(systems.shown().unwrap().guest, Guest::PureDarwin);
}

/// What is shown with these states of both of macOS's pages and iOS's.
fn macs(intel: State, silicon: State) -> Systems {
    let guests = [Guest::MacOs, Guest::MacOsArm64, Guest::Ios];
    with(guests, [intel, silicon, State::New])
}

fn shown(systems: &Systems) -> Guest {
    systems.shown().unwrap().guest
}

#[test]
fn macos_has_one_entry_for_both_of_its_systems() {
    let systems = macs(State::New, State::New);
    let listed: Vec<_> = systems.listed().map(|page| page.guest).collect();
    assert_eq!(listed, [Guest::MacOs, Guest::Ios]);
    let versions = |guest| {
        let page = systems.pages.iter().find(|page| page.guest == guest);
        systems.versions(page.unwrap()).count()
    };
    assert_eq!((versions(Guest::MacOsArm64), versions(Guest::Ios)), (2, 1));
}

#[test]
fn macoss_entry_opens_the_one_in_use_until_one_is_picked() {
    let mut systems = macs(State::New, State::Off);
    systems.choose(Guest::MacOs);
    assert_eq!(shown(&systems), Guest::MacOsArm64);
    systems.pick(Guest::MacOs);
    assert_eq!(shown(&systems), Guest::MacOs);
    // The list tells of the other one while this one has nothing to say.
    systems.pages[1].status.state = State::Running;
    let told = systems.told_of(systems.shown().unwrap());
    assert_eq!(told.state, State::Running);
    // The pick stays while another system is looked at.
    systems.pick(Guest::Ios);
    assert_eq!(shown(&systems), Guest::Ios);
    systems.choose(Guest::MacOs);
    assert_eq!(shown(&systems), Guest::MacOs);
}

#[test]
fn a_macos_that_does_not_answer_leaves_the_entry_to_the_other() {
    let mut systems = macs(State::New, State::New);
    systems.pages[0].unavailable = Some("It is not here.".into());
    systems.choose(Guest::MacOs);
    assert_eq!(shown(&systems), Guest::MacOsArm64);
    assert_eq!(systems.versions(systems.shown().unwrap()).count(), 1);
}
