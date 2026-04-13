use anyhow::{Context, Result};
use serde::Serialize;
use std::path::Path;
use zbus::Connection;
use zbus::fdo::PropertiesProxy;
use zbus::names::InterfaceName;
use zbus::proxy;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

#[derive(Debug, Clone)]
pub struct UserSystemd {
    connection: Connection,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnitStatus {
    pub load_state: Option<String>,
    pub active_state: Option<String>,
    pub sub_state: Option<String>,
    pub unit_file_state: Option<String>,
    pub exec_main_pid: Option<u32>,
    pub object_path: Option<String>,
}

#[proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1",
    gen_blocking = false
)]
trait Manager {
    fn link_unit_files(
        &self,
        files: Vec<&str>,
        runtime: bool,
        force: bool,
    ) -> zbus::Result<Vec<(String, String, String)>>;

    fn reload(&self) -> zbus::Result<()>;
    fn start_unit(&self, name: &str, mode: &str) -> zbus::Result<OwnedObjectPath>;
    fn stop_unit(&self, name: &str, mode: &str) -> zbus::Result<OwnedObjectPath>;
    fn restart_unit(&self, name: &str, mode: &str) -> zbus::Result<OwnedObjectPath>;
    fn reset_failed_unit(&self, name: &str) -> zbus::Result<()>;
    fn get_unit(&self, name: &str) -> zbus::Result<OwnedObjectPath>;
    fn subscribe(&self) -> zbus::Result<()>;
}

impl UserSystemd {
    pub async fn connect() -> Result<Self> {
        let connection = Connection::session()
            .await
            .context("failed to connect to the user/session D-Bus")?;
        Ok(Self { connection })
    }

    pub async fn link_unit_file(&self, unit_path: &Path) -> Result<Vec<(String, String, String)>> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        let unit_path = unit_path
            .to_str()
            .with_context(|| format!("unit path is not valid UTF-8: {}", unit_path.display()))?;

        let changes = proxy
            .link_unit_files(vec![unit_path], false, true)
            .await
            .context("LinkUnitFiles() failed")?;

        proxy.reload().await.context("Reload() failed")?;
        Ok(changes)
    }

    pub async fn start_unit(&self, unit_name: &str) -> Result<()> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        proxy
            .start_unit(unit_name, "replace")
            .await
            .with_context(|| format!("StartUnit({unit_name}) failed"))?;
        Ok(())
    }

    pub async fn stop_unit(&self, unit_name: &str) -> Result<()> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        proxy
            .stop_unit(unit_name, "replace")
            .await
            .with_context(|| format!("StopUnit({unit_name}) failed"))?;
        Ok(())
    }

    pub async fn restart_unit(&self, unit_name: &str) -> Result<()> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        proxy
            .restart_unit(unit_name, "replace")
            .await
            .with_context(|| format!("RestartUnit({unit_name}) failed"))?;
        Ok(())
    }

    pub async fn reset_failed(&self, unit_name: &str) -> Result<()> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        proxy
            .reset_failed_unit(unit_name)
            .await
            .with_context(|| format!("ResetFailedUnit({unit_name}) failed"))?;
        Ok(())
    }

    pub async fn subscribe(&self) -> Result<()> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        proxy.subscribe().await.context("Subscribe() failed")?;
        Ok(())
    }

    pub async fn unit_status(&self, unit_name: &str) -> Result<UnitStatus> {
        let proxy = ManagerProxy::new(&self.connection).await?;
        let object_path = match proxy.get_unit(unit_name).await {
            Ok(path) => path,
            Err(_) => {
                return Ok(UnitStatus {
                    load_state: Some("not-found".to_owned()),
                    active_state: None,
                    sub_state: None,
                    unit_file_state: None,
                    exec_main_pid: None,
                    object_path: None,
                });
            }
        };

        let properties = PropertiesProxy::builder(&self.connection)
            .destination("org.freedesktop.systemd1")?
            .path(object_path.clone())?
            .build()
            .await?;

        let load_state =
            get_string_property(&properties, "org.freedesktop.systemd1.Unit", "LoadState").await?;
        let active_state =
            get_string_property(&properties, "org.freedesktop.systemd1.Unit", "ActiveState")
                .await?;
        let sub_state =
            get_string_property(&properties, "org.freedesktop.systemd1.Unit", "SubState").await?;
        let unit_file_state = get_string_property(
            &properties,
            "org.freedesktop.systemd1.Unit",
            "UnitFileState",
        )
        .await?;
        let exec_main_pid = get_u32_property(
            &properties,
            "org.freedesktop.systemd1.Service",
            "ExecMainPID",
        )
        .await?;

        Ok(UnitStatus {
            load_state,
            active_state,
            sub_state,
            unit_file_state,
            exec_main_pid,
            object_path: Some(object_path.to_string()),
        })
    }
}

async fn get_string_property(
    proxy: &PropertiesProxy<'_>,
    interface: &str,
    property: &str,
) -> Result<Option<String>> {
    let interface = InterfaceName::try_from(interface)
        .with_context(|| format!("invalid D-Bus interface name: {interface}"))?;

    match proxy.get(interface, property).await {
        Ok(value) => Ok(owned_value_to_string(value)),
        Err(_) => Ok(None),
    }
}

async fn get_u32_property(
    proxy: &PropertiesProxy<'_>,
    interface: &str,
    property: &str,
) -> Result<Option<u32>> {
    let interface = InterfaceName::try_from(interface)
        .with_context(|| format!("invalid D-Bus interface name: {interface}"))?;

    match proxy.get(interface, property).await {
        Ok(value) => Ok(owned_value_to_u32(value)),
        Err(_) => Ok(None),
    }
}

fn owned_value_to_string(value: OwnedValue) -> Option<String> {
    String::try_from(value).ok()
}

fn owned_value_to_u32(value: OwnedValue) -> Option<u32> {
    u32::try_from(value).ok()
}
