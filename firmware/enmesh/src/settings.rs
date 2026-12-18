//! # Persisted Settings
//!

// provide the enmesh primitives
use crate::prelude::*;
const TAG: &str = "[Settings]";

// provide the serialization traits
use serde::{Deserialize, Serialize};

// provide bluetooth support
use common::trouble_host;

#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    // TODO Mesh LoRa settings
    pub ux_settings: UxSettings,
    pub ble_settings: BleSettings,
    pub wifi_settings: WiFiSettings,
}

#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct UxSettings {
    // nothing yet...
}

/// maximum number of ble bonds (i.e. stored pairings)
pub const MAX_BLE_BONDS: u8 = 5;
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct BleSettings {
    bonds: [Option<crate::ble::StoredBleBond>; MAX_BLE_BONDS as usize],
    /// tracks wrapping of the array
    oldest_bond_index: u8,
}
impl BleSettings {
    /// add a new paired binding
    /// * if no binding slots are available, replaces the oldest binding slot
    /// returns the index of the added bond
    pub fn add_binding(&mut self, new_bond: trouble_host::BondInformation) -> usize {
        // replace the oldest
        let index: usize = self.oldest_bond_index.into();
        debug!("{TAG} replacing the oldest bond @ {}", index);
        self.bonds[index] = Some(new_bond.into());
        self.oldest_bond_index = (self.oldest_bond_index + 1) % MAX_BLE_BONDS;
        return index.into();
    }
}

#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct WiFiSettings {
    // pub essid: Option<heapless::string::String<32>>,
    // pub password: Option<heapless::string::String<32>>,
}

// #[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
// pub struct MeshtasticSettings {
//     /// if enabled, the LoRa task will handle Meshtastic
//     pub enabled: bool,
//     pub lora_config: crate::lora::EnmeshLoRaConfig,
//     /// determines how non-volatile storage to allocate to Meshtastic packets
//     /// 0 - none, 100 - maximum storage
//     pub storage_weight: u8,
// }

// #[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
// pub struct MeshCoreSettings {
//     /// if enabled, the LoRa task will handle MeshCore
//     pub enabled: bool,
//     pub lora_config: crate::lora::EnmeshLoRaConfig,

//     /// determines how non-volatile storage to allocate to Meshtastic packets
//     /// 0 - none, 100 - maximum storage
//     pub storage_weight: u8,
// }

//------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use common::trouble_host;

    #[test]
    fn ble_add_binding() {
        let mut ble_settings = BleSettings::default();

        // should be able to fill the bond array
        let binding = trouble_host::BondInformation::new(
            trouble_host::Identity {
                addr: trouble_host::Address::random([0u8; 6]),
                irk: None,
            },
            trouble_host::LongTermKey::from_le_bytes([0u8; 16]),
            trouble_host::connection::SecurityLevel::EncryptedAuthenticated,
            true, /* is_bonded */
        );
        for i in 0..MAX_BLE_BONDS {
            assert_eq!(i as usize, ble_settings.add_binding(binding.clone()));
            let bond = &ble_settings.bonds[i as usize].clone().unwrap();
            assert_eq!(bond.peer_address, binding.identity.addr.addr.into_inner());
        }

        // upon full bond array, should replace oldest
        let new_binding = trouble_host::BondInformation::new(
            trouble_host::Identity {
                addr: trouble_host::Address::random([0xFFu8; 6]),
                irk: None,
            },
            trouble_host::LongTermKey::from_le_bytes([0u8; 16]),
            trouble_host::connection::SecurityLevel::EncryptedAuthenticated,
            true, /* is_bonded */
        );
        for i in 0..MAX_BLE_BONDS {
            assert_eq!(i as usize, ble_settings.add_binding(new_binding.clone()));
            let bond = &ble_settings.bonds[i as usize].clone().unwrap();
            assert_eq!(
                bond.peer_address,
                new_binding.identity.addr.addr.into_inner()
            );
        }
    }
}
