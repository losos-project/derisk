use super::*;
use crate::Machine;

/// A domain with `devices` in it, in `state`.
fn machine(metadata: &str, devices: &str, state: State) -> Machine {
    let xml = format!(
        "<domain><name>work</name><uuid>u</uuid><metadata>{metadata}</metadata>\
         <memory>1024</memory><devices>{devices}</devices></domain>"
    );
    Machine::from_xml(&xml, state).unwrap()
}

/// The guest agent's channel, with `state` as libvirt writes it.
fn channel(state: &str) -> String {
    format!(
        "<channel type='unix'><target type='virtio' name='org.qemu.guest_agent.0'{state}/></channel>"
    )
}

#[test]
fn a_machine_is_starting_until_its_agent_answers() {
    let phase = |agent: &str, state| machine("", &channel(agent), state).phase();
    assert_eq!(phase("", State::Running), Phase::Starting);
    assert_eq!(
        phase(" state='disconnected'", State::Running),
        Phase::Starting
    );
    assert_eq!(phase(" state='connected'", State::Running), Phase::Running);
    assert_eq!(
        phase(" state='disconnected'", State::ShuttingDown),
        Phase::ShuttingDown
    );
    assert_eq!(phase("", State::Off), Phase::Off);
    assert_eq!(phase("", State::Crashed), Phase::Failed);
}

#[test]
fn a_machine_nothing_answers_for_is_running_as_soon_as_it_is_on() {
    let spice =
        "<channel type='spicevmc'><target type='virtio' name='com.redhat.spice.0'/></channel>";
    let without = machine("", spice, State::Running);
    assert_eq!(without.agent, Agent::None);
    assert_eq!(without.phase(), Phase::Running);
    // Installing from a CD: no agent in it until the person adds one.
    let installing = "<pm:machine xmlns:pm='https://losos-project.github.io/xmlns/pm-machine/1'>\
                      <pm:system>linux</pm:system></pm:machine>";
    let installing = machine(
        installing,
        &channel(" state='disconnected'"),
        State::Running,
    );
    assert_eq!(installing.agent, Agent::Silent);
    assert_eq!(installing.phase(), Phase::Running);
}
