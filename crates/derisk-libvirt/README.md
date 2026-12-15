# derisk-libvirt

The calls derisk makes of libvirt, spoken in libvirt's own RPC protocol (XDR
over the daemon's unix socket, `src/remote/remote_protocol.x` and
`qemu_protocol.x` in libvirt's tree) instead of through its C library.
Nothing links `libvirt.so`, so building derisk needs no libvirt headers and
an image carrying derisk does not carry libvirt because of it.

It does exactly what `derisk-machines` needs and no more:

| libvirt API                         | procedure                          |
| ----------------------------------- | ---------------------------------- |
| `virConnectOpen`, `...ReadOnly`     | `AUTH_LIST`, `AUTH_POLKIT`, `CONNECT_OPEN` |
| `virConnectListAllDomains`          | `CONNECT_LIST_ALL_DOMAINS`         |
| `virDomainLookupByName`             | `DOMAIN_LOOKUP_BY_NAME`            |
| `virDomainGetState`                 | `DOMAIN_GET_STATE`                 |
| `virDomainGetXMLDesc`               | `DOMAIN_GET_XML_DESC`              |
| `virDomainIsActive`                 | `DOMAIN_IS_ACTIVE`                 |
| `virDomainCreate`                   | `DOMAIN_CREATE`                    |
| `virDomainCreateXML`                | `DOMAIN_CREATE_XML`                |
| `virDomainShutdown`                 | `DOMAIN_SHUTDOWN`                  |
| `virDomainDestroy`                  | `DOMAIN_DESTROY`                   |
| `virDomainQemuAgentCommand`         | `QEMU_PROC_DOMAIN_AGENT_COMMAND`   |

Authentication is `none` or `polkit`, the two a local socket offers; SASL is
for the daemon's TCP listeners and is refused. The tests run against a fake
daemon in the process; `cargo test -p derisk-libvirt -- --ignored` runs them
against the real one on the machine.
