//! Validation and representation of UDP and multicast transport settings.
//!
//! [`DatagramConfig`] records the local bind, peer/group, interface, and packet bounds needed by
//! [`DatagramTransport`](super::DatagramTransport). The constructors reject invalid address-family
//! combinations before socket creation, so the transport can focus on nonblocking send/receive
//! behavior.

use super::{TransportError, TransportErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// One validated multicast group and receive interface.
///
/// Interface existence and permission are checked by the OS when binding the
/// backend. Membership is not source authentication or venue channel validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MulticastMembership(pub(super) Membership);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Membership {
    V4 {
        group: Ipv4Addr,
        interface: Ipv4Addr,
    },
    V6 {
        group: Ipv6Addr,
        interface: u32,
    },
}

impl MulticastMembership {
    /// Selects an IPv4 multicast group and unicast local interface address.
    /// An unspecified interface explicitly delegates selection to the OS.
    ///
    /// # Errors
    /// Rejects a non-multicast group or multicast/limited-broadcast interface.
    pub fn ipv4(group: Ipv4Addr, interface: Ipv4Addr) -> Result<Self, TransportError> {
        if !group.is_multicast() || !valid_v4_interface(interface) {
            return Err(invalid());
        }
        Ok(Self(Membership::V4 { group, interface }))
    }

    /// Selects an IPv6 multicast group and explicit nonzero local interface index.
    ///
    /// # Errors
    /// Rejects non-multicast or reserved-scope groups and interface index zero.
    pub fn ipv6(group: Ipv6Addr, interface: u32) -> Result<Self, TransportError> {
        if !valid_v6_group(group) || interface == 0 {
            return Err(invalid());
        }
        Ok(Self(Membership::V6 { group, interface }))
    }

    /// Returns the selected multicast group.
    pub fn group(self) -> IpAddr {
        match self.0 {
            Membership::V4 { group, .. } => IpAddr::V4(group),
            Membership::V6 { group, .. } => IpAddr::V6(group),
        }
    }
}

/// Bounded UDP socket configuration, immutable after a backend is published.
///
/// At most 32 distinct group/interface memberships are allowed. Multicast receive
/// sockets bind the wildcard address for their family; their port selects the
/// destination channel. IPv6 sockets are IPv6-only, excluding mapped IPv4 traffic.
/// OS kernel queues are separate from the application's datagram size bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatagramConfig {
    pub(super) bind: SocketAddr,
    pub(super) max_datagram: usize,
    pub(super) memberships: Vec<MulticastMembership>,
    pub(super) reuse_address: bool,
    pub(super) loopback: bool,
    pub(super) hops: u8,
    pub(super) outgoing_v4: Ipv4Addr,
    pub(super) outgoing_v6: u32,
}

impl DatagramConfig {
    /// Validates a resolved local address and positive payload cap up to 65,507.
    ///
    /// Port zero requests an ephemeral local port. Multicast loopback defaults to
    /// enabled, multicast TTL/hops to one, reuse to disabled, and outgoing interface
    /// to OS selection. IPv6 multicast sends require an explicit interface choice.
    ///
    /// # Errors
    /// Rejects multicast/limited-broadcast/mapped local addresses, invalid bounds
    /// and IPv6 flow labels. Interface availability remains an OS bind check.
    pub fn new(bind: SocketAddr, max_datagram: usize) -> Result<Self, TransportError> {
        if max_datagram == 0
            || max_datagram > 65_507
            || bind.ip().is_multicast()
            || matches!(bind, SocketAddr::V4(address) if address.ip().is_broadcast())
            || matches!(bind, SocketAddr::V6(address) if address.ip().to_ipv4_mapped().is_some() || address.flowinfo() != 0)
        {
            return Err(invalid());
        }
        Ok(Self {
            bind,
            max_datagram,
            memberships: Vec::new(),
            reuse_address: false,
            loopback: true,
            hops: 1,
            outgoing_v4: Ipv4Addr::UNSPECIFIED,
            outgoing_v6: 0,
        })
    }

    /// Adds a distinct receive membership, validating before changing this config.
    ///
    /// # Errors
    /// Rejects non-wildcard binds, family mismatch, duplicates, more than 32
    /// memberships or allocation failure. Rejection preserves prior configuration.
    pub fn add_membership(
        &mut self,
        membership: MulticastMembership,
    ) -> Result<(), TransportError> {
        if !self.bind.ip().is_unspecified()
            || self.bind.is_ipv4() != membership.group().is_ipv4()
            || self.memberships.contains(&membership)
        {
            return Err(invalid());
        }
        if self.memberships.len() >= 32 {
            return Err(TransportError::new(TransportErrorKind::LimitExceeded));
        }
        self.memberships
            .try_reserve_exact(1)
            .map_err(|_| TransportError::new(TransportErrorKind::LimitExceeded))?;
        self.memberships.push(membership);
        Ok(())
    }

    /// Selects the outgoing IPv4 multicast interface; unspecified means OS choice.
    /// Receive memberships retain their independently selected interfaces.
    ///
    /// # Errors
    /// Rejects an IPv6 bind or multicast/limited-broadcast interface without mutation.
    pub fn set_multicast_interface_v4(
        &mut self,
        interface: Ipv4Addr,
    ) -> Result<(), TransportError> {
        if !self.bind.is_ipv4() || !valid_v4_interface(interface) {
            return Err(invalid());
        }
        self.outgoing_v4 = interface;
        Ok(())
    }

    /// Selects an explicit outgoing IPv6 multicast interface index.
    ///
    /// # Errors
    /// Rejects an IPv4 bind or zero interface without mutation.
    pub fn set_multicast_interface_v6(&mut self, interface: u32) -> Result<(), TransportError> {
        if !self.bind.is_ipv6() || interface == 0 {
            return Err(invalid());
        }
        self.outgoing_v6 = interface;
        Ok(())
    }

    /// Sets pre-bind `SO_REUSEADDR`; sharing/delivery semantics remain OS-specific.
    /// This is opt-in and does not enable `SO_REUSEPORT` or promise load balancing.
    pub fn set_reuse_address(&mut self, reuse: bool) {
        self.reuse_address = reuse;
    }

    /// Selects local multicast loopback according to the platform socket option.
    pub fn set_multicast_loopback(&mut self, enabled: bool) {
        self.loopback = enabled;
    }

    /// Sets IPv4 multicast TTL or IPv6 multicast hop limit. Zero confines delivery
    /// to the local host where supported; it does not select an interface.
    pub fn set_multicast_hops(&mut self, hops: u8) {
        self.hops = hops;
    }

    /// Returns the requested bind address; port zero is resolved during binding.
    pub fn bind_address(&self) -> SocketAddr {
        self.bind
    }

    /// Returns the maximum admitted payload and required caller output size.
    pub fn max_datagram(&self) -> usize {
        self.max_datagram
    }

    /// Returns the validated receive memberships in admission order.
    pub fn memberships(&self) -> &[MulticastMembership] {
        &self.memberships
    }

    pub(super) fn validate_destination(
        &self,
        destination: SocketAddr,
    ) -> Result<(), TransportError> {
        if destination.port() == 0
            || destination.ip().is_unspecified()
            || destination.is_ipv4() != self.bind.is_ipv4()
        {
            return Err(invalid());
        }
        match destination {
            SocketAddr::V4(address) if address.ip().is_broadcast() => Err(invalid()),
            SocketAddr::V6(address) => {
                let group = *address.ip();
                if group.to_ipv4_mapped().is_some() || address.flowinfo() != 0 {
                    return Err(invalid());
                }
                if group.is_multicast()
                    && (!valid_v6_group(group)
                        || (self.outgoing_v6 == 0 && address.scope_id() == 0)
                        || (self.outgoing_v6 != 0
                            && address.scope_id() != 0
                            && self.outgoing_v6 != address.scope_id()))
                {
                    return Err(invalid());
                }
                if group.is_unicast_link_local() && address.scope_id() == 0 {
                    return Err(invalid());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

fn valid_v4_interface(interface: Ipv4Addr) -> bool {
    !interface.is_multicast() && !interface.is_broadcast()
}

fn valid_v6_group(group: Ipv6Addr) -> bool {
    group.is_multicast() && !matches!(group.octets()[1] & 0x0f, 0 | 15)
}

fn invalid() -> TransportError {
    TransportError::new(TransportErrorKind::InvalidInput)
}

#[cfg(test)]
#[path = "datagram_config_tests.rs"]
mod tests;
