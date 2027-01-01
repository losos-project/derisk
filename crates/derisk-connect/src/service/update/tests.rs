use super::Version;

#[test]
fn the_running_version_is_the_image_s() {
    let text = "NAME=\"LosOS Desktop\"\nIMAGE_ID=\"losos-desktop\"\nIMAGE_VERSION=20261231.745\n";
    let version = Version::read(text).unwrap();
    assert_eq!(version.name(), "20261231.745");
    assert_eq!(Version::read("NAME=NixOS\nIMAGE_ID=\"\"\n"), None);
}

#[test]
fn a_later_version_beside_it_waits_for_a_restart() {
    let text = "IMAGE_ID=losos\nIMAGE_VERSION=0.9.20261231\n";
    let version = Version::read(text).unwrap();
    assert!(version.is_before("losos_0.10.20261231"));
    assert!(version.is_before("losos_0.9.20270101"));
    assert!(!version.is_before("losos_0.9.20261231"));
    assert!(!version.is_before("losos_0.9.20261230"));
    assert!(!version.is_before("other_1.0"));
    assert!(!version.is_before("_empty"));
}
