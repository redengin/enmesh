// provide the shared crates via re-export
use common::*;

// provide access to esp32 hardware
use soc_esp32::*;

// provide logging primitives
use log::*;

// provide scheduling primitives
use enmesh_firmware::prelude::*;

/// Thread to periodically update the persistent storage
#[embassy_executor::task]
pub async fn task_persisted_settings(
    global_state: &'static RwLock<NoopRawMutex, enmesh_firmware::State>,
    mut persisted_settings_manager: enmesh_firmware::persisted_settings::PersistedSettingsManager,
    mut settings_partition_a: Option<onchip_storage::Partition>,
    mut settings_partition_b: Option<onchip_storage::Partition>,
) {
    persisted_settings_manager
        .run(
            global_state,
            settings_partition_a.as_mut(),
            settings_partition_b.as_mut(),
        )
        .await;

    error!("Persisted Settings task ended");
}
