//! The Machines app's state, without a libvirt to ask.

use derisk_machines::{Label, Machine, MachinesModel, NewMachine, State, TemplateRef, made_from};

fn machine(name: &str, label: Label) -> Machine {
    Machine {
        name: name.into(),
        uuid: format!("{name}-uuid"),
        label,
        template: Some(TemplateRef {
            name: "losos-guest".into(),
            digest: "d".into(),
        }),
        system: None,
        screen: false,
        memory_mib: 2048,
        cpus: 2,
        state: State::Off,
        cid: None,
        service: false,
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
    model.unavailable = Some("no libvirt".into());
    assert!(!model.has_sidebar());
    model.machines = vec![machine("work", Label::Blue)];
    assert!(model.has_sidebar());
}
