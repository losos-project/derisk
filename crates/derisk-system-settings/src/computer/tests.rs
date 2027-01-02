use std::{fs, path::PathBuf};

use super::{Computer, device::Device, processor::Processor};

/// The files of a computer that is not this one.
struct Files(PathBuf);

impl Files {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("derisk-{name}-{}", std::process::id()));
        for (file, text) in files {
            let file = root.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        Self(root)
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_laptop_is_read_by_the_names_it_was_sold_under() {
    let gib = 1024_u64 * 1024 * 1024;
    let board = format!(
        "I:1\nE:ID_VENDOR=LENOVO\nE:ID_MODEL=ThinkPad T14 Gen 5\nE:MEMORY_ARRAY_NUM_DEVICES=2\n\
         E:MEMORY_DEVICE_0_SIZE={0}\nE:MEMORY_DEVICE_1_SIZE={0}\nE:MEMORY_DEVICE_1_RANK=1\n",
        16 * gib
    );
    let files = Files::new(
        "laptop",
        &[
            ("run/udev/data/+dmi:id", &board),
            ("sys/class/dmi/id/product_name", "21MLS0XX00\n"),
            ("sys/class/dmi/id/bios_version", "R2NET40W (1.14 )\n"),
            ("proc/meminfo", "MemTotal:       32000000 kB\n"),
            ("proc/sys/kernel/osrelease", "6.18.2\n"),
            ("sys/bus/pci/devices/0000:00:02.0/class", "0x030000\n"),
            (
                "run/udev/data/+pci:0000:00:02.0",
                "E:ID_VENDOR_FROM_DATABASE=Intel Corporation\n\
                 E:ID_MODEL_FROM_DATABASE=TigerLake-LP GT2 [Iris Xe Graphics]\n",
            ),
            ("sys/bus/pci/devices/0000:00:1f.3/class", "0x040300\n"),
            (
                "run/udev/data/+pci:0000:00:1f.3",
                "E:ID_MODEL_FROM_DATABASE=Sound\n",
            ),
            ("sys/block/nvme0n1/size", "2000409264\n"),
            ("sys/block/nvme0n1/removable", "0\n"),
            (
                "sys/block/nvme0n1/device/model",
                "Samsung SSD 990 PRO 1TB   \n",
            ),
            ("sys/block/sda/size", "60000000\n"),
            ("sys/block/sda/removable", "1\n"),
            ("sys/block/sda/device/model", "Stick\n"),
            ("sys/block/loop0/size", "2048\n"),
            ("sys/block/vda/size", "2000000000\n"),
            ("sys/block/vda/device/vendor", "0x1af4\n"),
        ],
    );
    let computer = Computer::under(&files.0);
    assert_eq!(computer.model(), Some("LENOVO ThinkPad T14 Gen 5"));
    assert_eq!(computer.memory(), Some("32 GiB"));
    assert_eq!(computer.graphics(), ["Intel Iris Xe Graphics"]);
    let disks = ["Samsung SSD 990 PRO 1TB, 1.0 TB", "1.0 TB"];
    assert_eq!(computer.disks(), disks);
    assert_eq!(computer.firmware(), Some("R2NET40W (1.14 )"));
    assert_eq!(computer.kernel(), Some("6.18.2"));
    assert_eq!(computer.processor(), None);
}

#[test]
fn without_udev_the_kernel_says_what_it_knows() {
    let files = Files::new(
        "plain",
        &[
            ("sys/class/dmi/id/sys_vendor", "HP\n"),
            ("sys/class/dmi/id/product_name", "HP EliteBook\n"),
            ("proc/meminfo", "MemTotal:       16252928 kB\n"),
            ("sys/bus/pci/devices/0000:01:00.0/class", "0x030200\n"),
        ],
    );
    let computer = Computer::under(&files.0);
    assert_eq!(computer.model(), Some("HP EliteBook"));
    assert_eq!(computer.memory(), Some("15.5 GiB"));
    assert!(computer.graphics().is_empty() && computer.disks().is_empty());
    assert_eq!(
        Computer::under(&files.0.join("nothing")),
        Computer::default()
    );
}

#[test]
fn a_model_keeps_its_brackets_and_a_blank_says_nothing() {
    let udev = "E:ID_VENDOR=QEMU\nE:ID_MODEL=Standard PC _Q35 + ICH9, 2009_\n";
    let board = "sys/class/dmi/id";
    let files = Files::new(
        "machine",
        &[
            ("run/udev/data/+dmi:id", udev),
            (&format!("{board}/product_family"), "\n"),
            (
                &format!("{board}/product_name"),
                "Standard PC (Q35 + ICH9, 2009)\n",
            ),
            (&format!("{board}/bios_version"), "unknown\n"),
        ],
    );
    let computer = Computer::under(&files.0);
    let model = "QEMU Standard PC (Q35 + ICH9, 2009)";
    assert_eq!(computer.model(), Some(model));
    assert_eq!(computer.firmware(), None);
}

#[test]
fn a_processor_is_named_once() {
    let read = |name: &str| {
        let cpuinfo = format!("processor\t: 0\nmodel name\t: {name}\n\nprocessor\t: 1\n");
        Processor::read(&cpuinfo).unwrap()
    };
    let intel = "Intel(R) Core(TM) i7-8550U CPU @ 1.80GHz";
    assert_eq!(read(intel), "Intel Core i7-8550U × 2");
    let amd = "AMD Ryzen 7 5800X 8-Core Processor";
    assert_eq!(read(amd), "AMD Ryzen 7 5800X × 2");
    let radeon = "AMD Ryzen 7 7840U w/ Radeon 780M Graphics";
    assert_eq!(read(radeon), format!("{radeon} × 2"));
}

#[test]
fn a_card_is_named_by_its_maker_and_what_is_on_its_box() {
    let name = |maker: &str, model: &str| {
        let text = format!("E:ID_VENDOR_FROM_DATABASE={maker}\nE:ID_MODEL_FROM_DATABASE={model}\n");
        let files = Files::new("card", &[("run/udev/data/+pci:1", &text)]);
        Device::named(&files.0, "+pci:1").product().unwrap()
    };
    let geforce = name("NVIDIA Corporation", "AD102 [GeForce RTX 4090]");
    assert_eq!(geforce, "NVIDIA GeForce RTX 4090");
    let radeon = name("Advanced Micro Devices, Inc. [AMD/ATI]", "Phoenix1");
    assert_eq!(radeon, "AMD/ATI Phoenix1");
    let machine = name("Red Hat, Inc.", "Virtio 1.0 GPU");
    assert_eq!(machine, "Red Hat Virtio 1.0 GPU");
}
