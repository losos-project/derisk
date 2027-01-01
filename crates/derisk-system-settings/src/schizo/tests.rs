use super::*;

#[test]
fn reads_the_status() {
    let status = Status::read(
        "mode=on\nkill-switch=on\nroute=on\nemulated=no\n\
         gateway=running\nbooted=yes\ntor-progress=45\ntor-step=requesting_descriptors\n\
         tor-problem=NOROUTE\ntor=connecting\nkernel=restart\n",
    )
    .unwrap();
    assert_eq!((status.gateway, status.tor), (Part::On, Tor::Connecting));
    assert_eq!((status.booted, status.progress), (Some(true), Some(45)));
    assert_eq!(status.problem.as_deref(), Some("NOROUTE"));
    assert!(status.restart && !status.emulated);
    let off = Status::read("mode=off\ngateway=shut off\ntor=off\n").unwrap();
    assert_eq!((off.on, off.gateway, off.tor), (false, Part::Off, Tor::Off));
    assert_eq!(Status::read("usage: …"), None);
}
