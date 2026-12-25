//! Starting the threads that watch libvirt, carry out orders and let the
//! guests in.

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Duration,
};

use crossbeam_channel::bounded;
use derisk_machines::{
    Hypervisor,
    display::{self, Sockets},
};
use tracing::{info, warn};

use super::{
    MachineDisplays,
    apps::cache_dir,
    opening::Openings,
    orders::{Order, carry_out},
};

/// How often libvirt is asked whether machines started or stopped.
const WATCH: Duration = Duration::from_secs(1);

/// Orders waiting for libvirt. Opening an app can take as long as its
/// machine takes to boot, and what is asked meanwhile waits its turn; past
/// this many, more are dropped with a warning rather than queued.
const ORDERS: usize = 8;

impl MachineDisplays {
    /// Starts watching libvirt and listening for guests. `None` without
    /// `$XDG_RUNTIME_DIR`, which a session always has.
    ///
    /// Where libvirt cannot be reached (a nested session on a developer's
    /// machine, say) the watch thread logs why and the session simply has
    /// no machines; likewise for the gate without vhost-vsock.
    pub fn start() -> Option<Self> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)?;
        let sockets = Sockets::new(&runtime);
        if let Err(e) = sockets.create() {
            warn!(error = %e, "cannot make the machines' socket directory");
            return None;
        }
        let (changes_tx, changes) = bounded(4);
        let (stop, stop_rx) = bounded::<()>(0);
        let spawned = std::thread::Builder::new()
            .name("derisk-machines-watch".into())
            .spawn(move || match Hypervisor::open_read_only() {
                Ok(hypervisor) => {
                    if let Err(e) =
                        derisk_machines::watch(&hypervisor, WATCH, &changes_tx, &stop_rx)
                    {
                        warn!(error = %e, "stopped watching machines");
                    }
                }
                Err(e) => info!(error = %e, "no machines: libvirt cannot be reached"),
            });
        if let Err(e) = spawned {
            warn!(error = %e, "cannot watch machines");
        }
        let (orders, orders_rx) = bounded::<Order>(ORDERS);
        let (heard_tx, heard) = bounded(ORDERS);
        let spawned = std::thread::Builder::new()
            .name("derisk-machines-orders".into())
            .spawn(move || carry_out(&orders_rx, &heard_tx));
        if let Err(e) = spawned {
            warn!(error = %e, "cannot drive machines");
        }
        let gate_sockets = sockets.clone();
        // The gate serves until the session ends; nothing joins it.
        let spawned = std::thread::Builder::new()
            .name("derisk-machines-gate".into())
            .spawn(move || {
                let served = Hypervisor::open_read_only()
                    .map_err(std::io::Error::other)
                    .and_then(|hypervisor| display::gate(&gate_sockets, &hypervisor));
                if let Err(e) = served {
                    info!(error = %e, "machines' windows cannot come in");
                }
            });
        if let Err(e) = spawned {
            warn!(error = %e, "cannot listen for machines' windows");
        }
        Some(Self {
            sockets,
            changes,
            _stop: stop,
            orders,
            opened: HashMap::new(),
            openings: Openings::default(),
            heard,
            machines: Vec::new(),
            apps: HashMap::new(),
            answered: HashMap::new(),
            asked: HashMap::new(),
            cache: cache_dir(),
            clients: HashMap::new(),
            failed: HashSet::new(),
            viewers: HashMap::new(),
            hidden: HashSet::new(),
        })
    }
}
