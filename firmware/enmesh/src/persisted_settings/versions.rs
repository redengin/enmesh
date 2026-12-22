// provide scheduling primitives
use crate::prelude::*;
const TAG: &str = "[PersistedSettings::Version]";

// provide the serialization traits
use serde::{Deserialize, Serialize};

/// old version id's will be recycled as they age out
#[derive(Serialize, Deserialize)]
pub enum Versions {
    V0 = 0, // started 05/2026
}
impl Versions {
    pub const fn current() -> Self {
        Self::V0
    }
}
/// number of bytes used to store Version
const HEADER_SIZE: usize = crate::storage::WordSize::max() as usize;
/// maximum size of a persisted settings storage
const SETTINGS_SIZE_MAX: usize = 1024;

/// load the settings (converted to current settings structure)
pub fn load(
    settings_partition: &mut impl crate::storage::Storage,
) -> Option<super::PersistedSettings> {
    // read the stored data
    let mut buffer = [0u8; SETTINGS_SIZE_MAX];
    match settings_partition.read(0, &mut buffer) {
        Ok(_) => trace!("{TAG} read settings storage"),
        Err(e) => {
            error!("{TAG} failed to read storage, {:?}", e);
            return None;
        }
    }

    match super::PersistedSettings::try_from(buffer.as_ref()) {
        Ok(persisted_settings) => return Some(persisted_settings),
        Err(e) => {
            error!("{TAG} failed to deserialize settings, {:?}", e);
            return None;
        }
    }
}

/// parse a buffer into a PersistedSettings object
impl TryFrom<&[u8]> for super::PersistedSettings {
    type Error = postcard::Error;

    fn try_from(buffer: &[u8]) -> Result<Self, Self::Error> {
        match postcard::from_bytes::<Versions>(buffer)? {
            Versions::V0 => {
                return postcard::from_bytes::<super::PersistedSettings>(&buffer[HEADER_SIZE..]);
            }
        }
    }
}

/// store the settings (using the current settings structure)
pub fn store(
    settings_partition: &mut impl crate::storage::Storage,
    id: u8,
    settings: crate::Settings,
) {
    // create the buffer to be stored
    let mut buffer = [0u8; SETTINGS_SIZE_MAX];
    match to_buffer(&mut buffer, id, settings) {
        Ok(size) => trace!("{TAG} serialized to {size} bytes"),
        Err(e) => {
            error!("{TAG} failed to serialize data, {:?}", e);
            return;
        }
    }

    // erase the partition
    match settings_partition.erase() {
        Ok(_) => trace!("{TAG} erased partition"),
        Err(e) => {
            error!("{TAG} failed to erase partition, {:?}", e);
            return;
        }
    }

    // write the data
    match settings_partition.write(0, &buffer) {
        Ok(_) => trace!("{TAG} wrote new settings to partition"),
        Err(e) => {
            error!("{TAG} failed to write settings, {:?}", e);
            return;
        }
    }
}

/// use postcard to serialize the persistent settings
fn to_buffer(
    mut buffer: &mut [u8],
    id: u8,
    settings: crate::Settings,
) -> Result<usize, postcard::Error> {
    let (mut header_buffer, mut data_buffer) = buffer.split_at_mut(HEADER_SIZE);

    // serialize the version information
    postcard::to_slice(&Versions::current(), &mut header_buffer)?;

    // serialize the persistent storage data
    let data = super::PersistedSettings { id, settings };
    let data_buffer = postcard::to_slice(&data, &mut data_buffer)?;

    Ok(HEADER_SIZE + data_buffer.len())
}

// TESTING
//--------------------------------------------------------------------------------
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_store_and_restore() {
        // store some settings
        let settings = crate::Settings::default();
        let mut buffer = [0u8; 1024];
        match to_buffer(&mut buffer, 0, settings.clone()) {
            Ok(size) => {}
            Err(e) => panic!("Failed to serialize settings, {:?}", e),
        }

        // load the settings back
        let persisted_settings: super::super::PersistedSettings =
            buffer.as_ref().try_into().unwrap();
        assert_eq!(0, persisted_settings.id);
        assert!(settings == persisted_settings.settings);
    }
}

// /// incremental version for persisted settings
// /// * only changes when there is a change to crate::Settings
// pub const CURRENT_VERSION: u8 = Versions::current() as u8;
// /// size (in bytes) of the serialized header
// const PERSISTED_SETTINGS_HEADER_SZ: usize = 1;
// /// size (in bytes) of the buffer (padded for generic alignment)
// pub const PERSISTED_SETTINGS_HEADER_BUFFER_SZ: usize = crate::storage::utils::buffer_size(
//     PERSISTED_SETTINGS_HEADER_SZ,
//     crate::storage::WordSize::max(),
// );
// /// stored version of Settings
// #[derive(Serialize, Deserialize)]
// pub(crate) struct PersistedSettingsHeader {
//     /// format used in this store (aka PersistedSettings_0, PersistedSettings_1, etc.)
//     /// * if the store version differs from the current version, the settings will
//     ///      be transmuted to the current version (using defaults for non-stored values)
//     pub version: u8,
// }
// impl PersistedSettingsHeader {
//     pub fn new() -> Self {
//         Self {
//             version: CURRENT_VERSION,
//         }
//     }

//     pub fn load(settings_partition: &mut impl crate::storage::Storage) -> Option<Self> {
//         // read the data from storage
//         let mut buffer = [0u8; PERSISTED_SETTINGS_HEADER_BUFFER_SZ];
//         match settings_partition.read(0, &mut buffer) {
//             Ok(()) => {
//                 debug!("{TAG} storage read successful");
//             }
//             Err(e) => {
//                 error!(
//                     "{TAG} storage read failed [buffer_sz: {}]: {:?}",
//                     buffer.len(),
//                     e
//                 );
//                 return None;
//             }
//         }

//         // deserialize the buffer
//         return match postcard::from_bytes::<PersistedSettingsHeader>(
//             &buffer[..PERSISTED_SETTINGS_HEADER_SZ + 1],
//         ) {
//             Ok(header) => {
//                 debug!("{TAG} deserialized");
//                 Some(header)
//             }
//             Err(e) => {
//                 error!(
//                     "{TAG} deserialization failed [buffer_sz: {}]: {e}",
//                     buffer.len()
//                 );
//                 None
//             }
//         };
//     }

//     /// Write the persisted settings header to storage
//     /// * assumes destination is erased
//     pub fn store(settings_partition: &mut impl crate::storage::Storage) {
//         // serialize the data
//         let mut buffer = [0u8; PERSISTED_SETTINGS_HEADER_BUFFER_SZ];
//         let header = PersistedSettingsHeader::new();
//         match postcard::to_slice(&header, &mut buffer) {
//             Ok(bytes) => {
//                 debug!("{TAG} serialization successful");
//                 if PERSISTED_SETTINGS_HEADER_SZ != bytes.len() {
//                     if PERSISTED_SETTINGS_HEADER_SZ < bytes.len() {
//                         // (see test validate_PERSISTED_SETTINGS_HEADER_SZ to find correct value)
//                         warn!(
//                             "{TAG} incorrect PERSISTED_SETTINGS_HEADER_SZ \
//                             (is: {PERSISTED_SETTINGS_HEADER_SZ}, should be at least: {})",
//                             bytes.len()
//                         );
//                     }
//                 }
//             }
//             Err(e) => {
//                 error!(
//                     "{TAG} serialization failed [buffer_sz: {PERSISTED_SETTINGS_HEADER_BUFFER_SZ}]: {e}"
//                 );
//             }
//         }

//         // write the header to storage
//         return match settings_partition.write(0, &buffer) {
//             Ok(()) => {
//                 debug!("{TAG} wrote to storage");
//             }
//             Err(e) => {
//                 error!("{TAG} failed write to storage: {:?}", e);
//             }
//         };
//     }
// }

// // TESTING
// //--------------------------------------------------------------------------------
// #[cfg(test)]
// mod tests {
//     use super::*;

// #[test]
// #[allow(non_snake_case)]
// fn validate_PERSISTED_SETTINGS_SZ() {
//     // FIXME postcard uses COBS, which has a dynamic serialized size

//     // create some settings
//     let settings = PersistedSettings::default();

//     // serialize the settings
//     const PERSISTED_SETTINGS_BUFFER_SZ_MAX: usize = 4096;
//     let mut buffer = [0u8; PERSISTED_SETTINGS_BUFFER_SZ_MAX];
//     match postcard::to_slice(&settings, &mut buffer) {
//         Ok(bytes) => {
//             let actual_len = bytes.len();
//             assert!(
//                 PERSISTED_SETTINGS_SZ >= actual_len,
//                 "incorrect PERSISTED_SETTINGS_SZ  (is: {PERSISTED_SETTINGS_SZ}, should be at least: {actual_len})"
//             );
//         }
//         Err(e) => {
//             panic!("failed to serialize: {e}");
//         }
//     }
// }

//     #[test]
//     #[allow(non_snake_case)]
//     fn validate_PERSISTED_SETTINGS_HEADER_SZ() {
//         let header = PersistedSettingsHeader::new();

//         let mut buffer = [0u8; PERSISTED_SETTINGS_HEADER_BUFFER_SZ];
//         match postcard::to_slice(&header, &mut buffer) {
//             Ok(bytes) => {
//                 let actual_len = bytes.len();
//                 assert!(
//                     PERSISTED_SETTINGS_HEADER_SZ >= actual_len,
//                     "incorrect PERSISTED_SETTINGS_HEADER_SZ  (is: {PERSISTED_SETTINGS_HEADER_SZ}, should be at least: {actual_len})"
//                 );
//             }
//             Err(e) => {
//                 panic!("failed to serialize: {e}");
//             }
//         }
//     }
// }
