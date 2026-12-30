use super::*;

/// What is kept of a running machine `losos-machine` made, trimmed to
/// what this crate reads plus enough around it to be realistic.
const RUNNING: &str = r#"<domain type='kvm' id='4'>
  <name>work</name>
  <uuid>6b1f4b6e-0c1e-4b2a-9d0e-6f6f8a0c2d11</uuid>
  <title>blue, from losos-guest</title>
  <metadata>
    <pm:machine xmlns:pm="https://losos-project.github.io/xmlns/pm-machine/1">
      <pm:label>blue</pm:label>
      <pm:template name="losos-guest" digest="9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"/>
    </pm:machine>
  </metadata>
  <memory unit='KiB'>2097152</memory>
  <currentMemory unit='KiB'>2097152</currentMemory>
  <vcpu placement='static'>2</vcpu>
  <devices>
    <emulator>/run/libvirt/nix-emulators/qemu-system-x86_64</emulator>
    <disk type='volume' device='disk'>
      <source pool='default' volume='pm-machine-work.qcow2'/>
      <target dev='vda' bus='virtio'/>
    </disk>
    <vsock model='virtio'>
      <cid auto='yes' address='3'/>
      <alias name='vsock0'/>
    </vsock>
  </devices>
</domain>"#;

#[test]
fn reads_a_running_machine() {
    let machine = Machine::from_xml(RUNNING, State::Running).unwrap();
    assert_eq!(machine.name, "work");
    assert_eq!(machine.uuid, "6b1f4b6e-0c1e-4b2a-9d0e-6f6f8a0c2d11");
    assert_eq!(machine.label, Label::Blue);
    assert_eq!(
        machine.template.as_ref().map(|t| t.name.as_str()),
        Some("losos-guest")
    );
    assert_eq!(machine.memory_mib, 2048);
    assert_eq!(machine.cpus, 2);
    assert_eq!(machine.cid, Some(3));
    assert!(machine.from_pm());
}

#[test]
fn reads_a_windows_machine_with_a_screen() {
    let xml = RUNNING
        .replace(
            r#"<pm:template name="losos-guest" digest="9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"/>"#,
            "<pm:system>windows</pm:system><pm:media name='win11' digest='aa'/>",
        )
        .replace(
            "<vsock model='virtio'>",
            "<graphics type='spice'><listen type='none'/></graphics><vsock model='virtio'>",
        );
    let machine = Machine::from_xml(&xml, State::Running).unwrap();
    assert_eq!(machine.template, None);
    assert_eq!(machine.system.as_deref(), Some("windows"));
    assert!(machine.is_windows());
    assert!(machine.screen);
    assert!(machine.from_pm());
    let template = Machine::from_xml(RUNNING, State::Running).unwrap();
    assert!(!template.screen && !template.is_windows());
}

#[test]
fn a_headless_gl_device_is_not_a_screen() {
    let xml = RUNNING.replace(
        "<vsock model='virtio'>",
        "<graphics type='egl-headless'><gl rendernode='/dev/dri/renderD128'/></graphics><vsock model='virtio'>",
    );
    let machine = Machine::from_xml(&xml, State::Running).unwrap();
    assert!(!machine.screen);
}

#[test]
fn a_service_machine_says_so() {
    let xml = RUNNING.replace(
        "<pm:label>blue</pm:label>",
        "<pm:label>black</pm:label><pm:service>true</pm:service>",
    );
    let machine = Machine::from_xml(&xml, State::Running).unwrap();
    assert!(machine.service);
    assert_eq!(machine.label, Label::Black);
    let person = Machine::from_xml(RUNNING, State::Running).unwrap();
    assert!(!person.service);
}

#[test]
fn a_stopped_machine_has_no_address() {
    // The last address can still be in the XML; it is not the
    // machine's while it is off, and another machine may have it now.
    let machine = Machine::from_xml(RUNNING, State::Off).unwrap();
    assert_eq!(machine.cid, None);
}

#[test]
fn a_domain_pm_did_not_make_is_gray() {
    let xml = "<domain type='kvm'><name>win11</name><uuid>u</uuid>\
               <memory>4194304</memory><devices/></domain>";
    let machine = Machine::from_xml(xml, State::Off).unwrap();
    assert_eq!(machine.label, Label::Gray);
    assert_eq!(machine.template, None);
    assert_eq!(machine.memory_mib, 4096);
    assert_eq!(machine.cpus, 1);
    assert!(!machine.from_pm());
}

#[test]
fn metadata_in_another_namespace_is_not_ours() {
    let xml = RUNNING.replace(
        "https://losos-project.github.io/xmlns/pm-machine/1",
        "https://example.org/other",
    );
    let machine = Machine::from_xml(&xml, State::Running).unwrap();
    assert_eq!(machine.label, Label::Gray);
    assert_eq!(machine.template, None);
}

#[test]
fn an_unknown_label_is_red_and_a_missing_one_gray() {
    let label = |label: &str| {
        let xml = RUNNING.replace("<pm:label>blue</pm:label>", label);
        Machine::from_xml(&xml, State::Running).unwrap().label
    };
    assert_eq!(label("<pm:label>teal</pm:label>"), Label::Red);
    assert_eq!(label("<pm:label/>"), Label::Red);
    assert_eq!(label(""), Label::Gray);
}

#[test]
fn memory_units() {
    let xml = RUNNING.replace("<memory unit='KiB'>2097152", "<memory unit='GiB'>3");
    assert_eq!(
        Machine::from_xml(&xml, State::Off).unwrap().memory_mib,
        3072
    );
    let xml = RUNNING.replace("<memory unit='KiB'>", "<memory unit='parsecs'>");
    assert!(Machine::from_xml(&xml, State::Off).is_err());
}

#[test]
fn broken_definitions_are_errors() {
    assert!(Machine::from_xml("<domain>", State::Off).is_err());
    assert!(Machine::from_xml("<domain><uuid>u</uuid></domain>", State::Off).is_err());
    let no_uuid = "<domain><name>a</name><memory>1</memory></domain>";
    assert!(matches!(
        Machine::from_xml(no_uuid, State::Off),
        Err(Error::Definition { name, .. }) if name == "a"
    ));
}

#[test]
fn states() {
    assert_eq!(State::of_running("running"), State::Running);
    assert_eq!(State::of_running("paused"), State::Paused);
    assert!(State::of_running("suspended").is_active());
    assert!(!State::Off.is_active());
}
