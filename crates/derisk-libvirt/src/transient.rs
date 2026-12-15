//! Machines nobody defined: `virDomainCreateXML`.

use crate::{Connection, Decoder, Domain, Encoder, REMOTE_PROGRAM, Result};

// `enum remote_procedure`.
const PROC_DOMAIN_CREATE_XML: i32 = 10;

/// `virDomainCreateFlags`, how [`Connection::domain_create_xml`] starts a
/// machine. Combine them with `|`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Start(pub u32);

impl Start {
    /// `VIR_DOMAIN_START_AUTODESTROY`: destroy the machine when the
    /// connection that started it closes.
    pub const AUTODESTROY: Start = Start(2);
}

impl std::ops::BitOr for Start {
    type Output = Start;

    fn bitor(self, other: Start) -> Start {
        Start(self.0 | other.0)
    }
}

impl Connection {
    /// `virDomainCreateXML`: starts a machine that is not defined, from its
    /// XML. It exists only while it runs: libvirt forgets it when it stops,
    /// and a disk or share it names is the only thing left behind.
    ///
    /// With [`Start::AUTODESTROY`] libvirt also pulls its plug when this
    /// connection closes, so a caller that dies takes its machine with it.
    pub fn domain_create_xml(&self, xml: &str, flags: Start) -> Result<Domain> {
        // remote_domain_create_xml_args { remote_nonnull_string xml_desc;
        // unsigned int flags; }
        let mut args = Encoder::default();
        args.string(xml).u32(flags.0);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_CREATE_XML, args)?;
        // ..._ret { remote_nonnull_domain dom; }
        Domain::decode(&mut Decoder::new(&reply))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        SYSTEM_URI, code,
        tests::{auth_none, daemon},
    };

    #[test]
    fn a_machine_is_made_from_its_xml() {
        let socket = daemon(
            "transient",
            Box::new(|prog, proc, args| {
                if let Some(answer) = auth_none(proc) {
                    return answer;
                }
                assert_eq!((prog, proc), (REMOTE_PROGRAM, PROC_DOMAIN_CREATE_XML));
                assert_eq!(args.string().unwrap(), "<domain/>");
                assert_eq!(args.u32().unwrap(), 2);
                let mut ret = Encoder::default();
                Domain {
                    name: "app".into(),
                    uuid: [1; 16],
                    id: 7,
                }
                .encode(&mut ret);
                Ok(ret.finish())
            }),
        );
        let connection = Connection::open_at(&socket, SYSTEM_URI, false).unwrap();
        let machine = connection
            .domain_create_xml("<domain/>", Start::AUTODESTROY)
            .unwrap();
        assert_eq!((machine.name.as_str(), machine.id), ("app", 7));
        assert_eq!(Start::AUTODESTROY | Start(4), Start(6));
    }

    /// Starts a machine from XML alone and sees it vanish: nothing defines
    /// it, so once it is off libvirt does not know it. Software emulation
    /// and no disk, so it runs where there is no KVM, and boots to nothing.
    #[test]
    #[ignore = "needs libvirtd and QEMU"]
    fn runs_a_machine_that_is_not_defined() {
        let name = format!("derisk-libvirt-test-{}", std::process::id());
        let xml = format!(
            "<domain type='qemu'><name>{name}</name><memory unit='MiB'>64</memory>\
             <os><type arch='x86_64' machine='q35'>hvm</type></os></domain>"
        );
        let connection = Connection::open(false).unwrap();
        let machine = connection
            .domain_create_xml(&xml, Start::AUTODESTROY)
            .unwrap();
        assert_eq!(machine.name, name);
        assert!(machine.id >= 0);
        assert!(connection.domain_is_active(&machine).unwrap());
        connection.domain_destroy(&machine).unwrap();
        let error = connection.lookup_domain_by_name(&name).unwrap_err();
        assert_eq!(error.code(), Some(code::NO_DOMAIN));
    }
}
