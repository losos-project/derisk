//! The calls about machines, each one message out and one back.

use crate::{
    Connection, Domain, Result,
    protocol::{
        DOMAIN_LIST_MAX, PROC_CONNECT_LIST_ALL_DOMAINS, PROC_DOMAIN_CREATE, PROC_DOMAIN_DESTROY,
        PROC_DOMAIN_GET_STATE, PROC_DOMAIN_GET_XML_DESC, PROC_DOMAIN_IS_ACTIVE,
        PROC_DOMAIN_LOOKUP_BY_NAME, PROC_DOMAIN_SHUTDOWN, PROC_QEMU_DOMAIN_AGENT_COMMAND,
        QEMU_PROGRAM, REMOTE_PROGRAM,
    },
    xdr::{Decoder, Encoder},
};

impl Connection {
    /// `virConnectListAllDomains` with no flags: every machine libvirt keeps
    /// a definition of, and any it runs without one.
    pub fn list_all_domains(&self) -> Result<Vec<Domain>> {
        // remote_connect_list_all_domains_args { int need_results;
        // unsigned int flags; }
        let mut args = Encoder::default();
        args.i32(1).u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_CONNECT_LIST_ALL_DOMAINS, args)?;
        // ..._ret { remote_nonnull_domain domains<>; unsigned int ret; }
        let mut reply = Decoder::new(&reply);
        (0..reply.count(DOMAIN_LIST_MAX)?)
            .map(|_| Domain::decode(&mut reply))
            .collect()
    }

    /// `virDomainLookupByName`.
    pub fn lookup_domain_by_name(&self, name: &str) -> Result<Domain> {
        // remote_domain_lookup_by_name_args { remote_nonnull_string name; }
        let mut args = Encoder::default();
        args.string(name);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_LOOKUP_BY_NAME, args)?;
        // ..._ret { remote_nonnull_domain dom; }
        Domain::decode(&mut Decoder::new(&reply))
    }

    /// `virDomainGetState`: the state, a `virDomainState`, and why.
    pub fn domain_state(&self, domain: &Domain) -> Result<(u32, u32)> {
        // remote_domain_get_state_args { dom; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_GET_STATE, args)?;
        // ..._ret { int state; int reason; }
        let mut reply = Decoder::new(&reply);
        Ok((reply.u32()?, reply.u32()?))
    }

    /// `virDomainGetXMLDesc` with no flags: the live definition.
    pub fn domain_xml(&self, domain: &Domain) -> Result<String> {
        // remote_domain_get_xml_desc_args { dom; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_GET_XML_DESC, args)?;
        // ..._ret { remote_nonnull_string xml; }
        Decoder::new(&reply).string()
    }

    /// `virDomainIsActive`.
    pub fn domain_is_active(&self, domain: &Domain) -> Result<bool> {
        // remote_domain_is_active_ret { int active; }
        let reply = self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_IS_ACTIVE,
            self.domain_args(domain),
        )?;
        Ok(Decoder::new(&reply).i32()? != 0)
    }

    /// `virDomainCreate`: starts the machine.
    pub fn domain_create(&self, domain: &Domain) -> Result<()> {
        self.call(REMOTE_PROGRAM, PROC_DOMAIN_CREATE, self.domain_args(domain))
            .map(drop)
    }

    /// `virDomainShutdown`: presses the machine's power button.
    pub fn domain_shutdown(&self, domain: &Domain) -> Result<()> {
        self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_SHUTDOWN,
            self.domain_args(domain),
        )
        .map(drop)
    }

    /// `virDomainDestroy`: pulls its plug.
    pub fn domain_destroy(&self, domain: &Domain) -> Result<()> {
        self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_DESTROY,
            self.domain_args(domain),
        )
        .map(drop)
    }

    /// `virDomainQemuAgentCommand`: sends `command`, a QMP-style JSON
    /// object, to the machine's guest agent and waits up to `timeout`
    /// seconds for what it answers.
    pub fn qemu_agent_command(
        &self,
        domain: &Domain,
        command: &str,
        timeout: i32,
    ) -> Result<Option<String>> {
        // qemu_domain_agent_command_args { dom; remote_nonnull_string cmd;
        // int timeout; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.string(command).i32(timeout).u32(0);
        let reply = self.call(QEMU_PROGRAM, PROC_QEMU_DOMAIN_AGENT_COMMAND, args)?;
        // qemu_domain_agent_command_ret { remote_string result; }
        Decoder::new(&reply).optional_string()
    }

    /// The body of the calls that take only a machine.
    fn domain_args(&self, domain: &Domain) -> Encoder {
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args
    }
}
