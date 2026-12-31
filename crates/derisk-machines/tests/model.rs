//! The Machines app's state, without machines to ask about.

use derisk_machines::{
    Act, Confirm, Label, Machine, MachinesModel, NewMachine, State, TemplateRef, made_from,
};

fn machine(name: &str, label: Label) -> Machine {
    Machine {
        name: name.into(),
        uuid: format!("{name}-uuid"),
        label,
        template: Some(TemplateRef {
            name: "losos-guest".into(),
            digest: "d".into(),
        }),
        memory_mib: 2048,
        cpus: 2,
        ..Machine::default()
    }
}

#[test]
fn a_new_machine_gets_a_free_name_and_label() {
    let machines = vec![
        machine("work", Label::Red),
        machine("work-2", Label::Orange),
    ];
    let form = NewMachine::new(&machines);
    assert_eq!(form.name, "work-3");
    assert_eq!(form.label, Label::Yellow);
    assert_eq!((form.memory_mib, form.cpus, form.disk_gib), (2048, 2, 32));
}

#[test]
fn cards_say_where_a_machine_came_from() {
    let mut odd = machine("win", Label::Gray);
    odd.template = None;
    assert_eq!(made_from(&odd), "Not made by pm");
    assert_eq!(made_from(&machine("work", Label::Blue)), "losos-guest");
    assert_eq!(Label::Blue.title(), "Blue");
}

#[test]
fn the_sidebar_shows_only_with_something_in_it() {
    let mut model = MachinesModel::new();
    model.unavailable = Some("no keeper".into());
    assert!(!model.has_sidebar());
    model.machines = vec![machine("work", Label::Blue)];
    assert!(model.has_sidebar());
}

#[test]
fn what_loses_something_is_a_question_first() {
    let mut model = MachinesModel::new();
    let off = machine("work", Label::Blue);
    model.machines = vec![off.clone()];
    assert!(model.can(Act::Start, &off) && !model.can(Act::ForceOff, &off));
    model.ask(Act::ForceOff);
    assert_eq!(model.confirm, None, "it is off already");
    model.ask(Act::Remove);
    assert_eq!(model.confirm, Some(Confirm::Remove("work".into())));

    model.machines[0].state = State::Running;
    model.ask(Act::ForceOff);
    assert_eq!(model.confirm, Some(Confirm::ForceOff("work".into())));
    model.busy = Some("Starting home".into());
    assert!(!model.can(Act::ShutDown, &model.machines[0]));
}
