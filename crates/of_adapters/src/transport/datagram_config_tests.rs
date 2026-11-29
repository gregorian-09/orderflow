//! Unit tests for datagram bind and multicast configuration validation.
//!
//! The cases cover IPv4/IPv6 address-family compatibility, group/interface constraints, and invalid
//! configurations rejected before socket creation. They pin the preconditions consumed by
//! `DatagramTransport`.

use super::*;

fn v4() -> DatagramConfig {
    DatagramConfig::new("0.0.0.0:0".parse().unwrap(), 8192).unwrap()
}
fn v6() -> DatagramConfig {
    DatagramConfig::new("[::]:0".parse().unwrap(), 8192).unwrap()
}
fn member(group: u8) -> MulticastMembership {
    MulticastMembership::ipv4(Ipv4Addr::new(239, 192, 1, group), Ipv4Addr::LOCALHOST).unwrap()
}

#[test]
fn invalid_addresses_and_limits_cannot_create_configuration() {
    for address in [
        "224.0.0.1:10",
        "255.255.255.255:0",
        "[ff02::1]:10",
        "[::ffff:127.0.0.1]:10",
    ] {
        assert_eq!(
            DatagramConfig::new(address.parse().unwrap(), 8192)
                .unwrap_err()
                .kind(),
            TransportErrorKind::InvalidInput
        );
    }
    for cap in [0, 65_508, usize::MAX] {
        assert!(DatagramConfig::new("127.0.0.1:0".parse().unwrap(), cap).is_err());
    }
    assert!(DatagramConfig::new("[::1]:0".parse().unwrap(), 65_507).is_ok());
}

#[test]
fn memberships_reject_invalid_group_interface_and_scope() {
    for group in [
        Ipv4Addr::UNSPECIFIED,
        Ipv4Addr::LOCALHOST,
        Ipv4Addr::BROADCAST,
    ] {
        assert!(MulticastMembership::ipv4(group, Ipv4Addr::LOCALHOST).is_err());
    }
    for interface in [Ipv4Addr::BROADCAST, Ipv4Addr::new(224, 1, 2, 3)] {
        assert!(MulticastMembership::ipv4(Ipv4Addr::new(239, 1, 2, 3), interface).is_err());
    }
    for group in ["::", "::1", "ff00::1", "ff0f::1"] {
        assert!(MulticastMembership::ipv6(group.parse().unwrap(), 1).is_err());
    }
    assert!(MulticastMembership::ipv6("ff02::1".parse().unwrap(), 0).is_err());
}

#[test]
fn membership_admission_is_bounded_and_failure_preserves_configuration() {
    let mut config = v4();
    for group in 1..=32 {
        config.add_membership(member(group)).unwrap();
    }
    let original = config.clone();
    assert_eq!(
        config.add_membership(member(33)).unwrap_err().kind(),
        TransportErrorKind::LimitExceeded
    );
    assert_eq!(config, original);
    assert_eq!(
        config.add_membership(member(1)).unwrap_err().kind(),
        TransportErrorKind::InvalidInput
    );
    assert_eq!(config, original);
    let ipv6 = MulticastMembership::ipv6("ff02::1".parse().unwrap(), 1).unwrap();
    assert!(config.add_membership(ipv6).is_err());
    assert_eq!(config, original);
    let mut unicast = DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap();
    let original = unicast.clone();
    assert!(unicast.add_membership(member(1)).is_err());
    assert_eq!(unicast, original);
}

#[test]
fn independent_interfaces_and_failed_setters_preserve_existing_settings() {
    let mut config = v4();
    config.add_membership(member(1)).unwrap();
    config
        .add_membership(
            MulticastMembership::ipv4(Ipv4Addr::new(239, 192, 1, 1), Ipv4Addr::UNSPECIFIED)
                .unwrap(),
        )
        .unwrap();
    config
        .set_multicast_interface_v4(Ipv4Addr::LOCALHOST)
        .unwrap();
    let original = config.clone();
    assert!(config
        .set_multicast_interface_v4(Ipv4Addr::BROADCAST)
        .is_err());
    assert!(config.set_multicast_interface_v6(1).is_err());
    assert_eq!(config, original);
    let mut config = v6();
    config.set_multicast_interface_v6(7).unwrap();
    let original = config.clone();
    assert!(config.set_multicast_interface_v6(0).is_err());
    assert!(config
        .set_multicast_interface_v4(Ipv4Addr::LOCALHOST)
        .is_err());
    assert_eq!(config, original);
}

#[test]
fn destinations_enforce_family_and_explicit_consistent_ipv6_scopes() {
    let config = v4();
    for address in [
        "0.0.0.0:1",
        "255.255.255.255:1",
        "127.0.0.1:0",
        "[::1]:1",
        "[::ffff:127.0.0.1]:1",
    ] {
        assert!(config
            .validate_destination(address.parse().unwrap())
            .is_err());
    }
    for address in ["127.0.0.1:1", "239.192.1.1:1234"] {
        assert!(config
            .validate_destination(address.parse().unwrap())
            .is_ok());
    }
    let mut config = v6();
    for address in [
        "[::]:1",
        "[::1]:0",
        "[::ffff:127.0.0.1]:1",
        "[ff02::1]:1",
        "[fe80::1]:1",
        "[ff00::1%7]:1",
        "[ff0f::1%7]:1",
    ] {
        assert!(
            config
                .validate_destination(address.parse().unwrap())
                .is_err(),
            "accepted {address}"
        );
    }
    assert!(config
        .validate_destination("[ff02::1%7]:1".parse().unwrap())
        .is_ok());
    config.set_multicast_interface_v6(7).unwrap();
    assert!(config
        .validate_destination("[ff02::1]:1".parse().unwrap())
        .is_ok());
    assert!(config
        .validate_destination("[ff02::1%8]:1".parse().unwrap())
        .is_err());
    assert!(config
        .validate_destination("[fe80::1%7]:1".parse().unwrap())
        .is_ok());
}
