use anyhow::Result;
use std::path::Path;

use crate::image::ImageRecord;

#[derive(Debug, Clone)]
pub struct RenderedUnit {
    pub unit_name: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct UnitInput<'a> {
    pub cluster_name: &'a str,
    pub image: &'a ImageRecord,
    pub port: u16,
    pub config_dir: &'a Path,
}

pub fn render_unit(input: &UnitInput<'_>) -> Result<RenderedUnit> {
    let unit_name = unit_name_for_cluster(input.cluster_name);
    let ro_hash_sig = input
        .image
        .root_hash_signature_path
        .as_ref()
        .map(|p| format!("RootHashSignature={}\n", p.display()))
        .unwrap_or_default();
    let verity_data = input
        .image
        .verity_data_path
        .as_ref()
        .map(|p| format!("RootVerity={}\n", p.display()))
        .unwrap_or_default();

    let text = format!(
        concat!(
            "[Unit]\n",
            "Description=Biven PostgreSQL cluster {cluster_name}\n",
            "Documentation=https://www.postgresql.org/download/linux/redhat/\n",
            "Documentation=https://www.postgresql.org/docs/current/server-start.html\n",
            "\n",
            "[Service]\n",
            "Type=exec\n",
            "RootImage={root_image}\n",
            "RootHash={root_hash}\n",
            "{root_hash_signature}",
            "{root_verity}",
            "StateDirectory=biven/clusters/{cluster_name}\n",
            "StateDirectoryMode=0700\n",
            "RuntimeDirectory=biven/{cluster_name}\n",
            "RuntimeDirectoryMode=0755\n",
            "BindReadOnlyPaths={config_dir}/postgresql.conf:/etc/biven/postgresql.conf\n",
            "BindReadOnlyPaths={config_dir}/pg_hba.conf:/etc/biven/pg_hba.conf\n",
            "Environment=PGDATA=/var/lib/biven/clusters/{cluster_name}/data\n",
            "Environment=PGPORT={port}\n",
            "ExecStartPre=/usr/bin/sh -euxc 'test -f \"$PGDATA/PG_VERSION\" || {pg_bin_dir}/initdb -D \"$PGDATA\" --auth-local=peer --auth-host=scram-sha-256'\n",
            "ExecStart={pg_bin_dir}/postgres -D ${{PGDATA}} -c config_file=/etc/biven/postgresql.conf -c hba_file=/etc/biven/pg_hba.conf -c port=${{PGPORT}} -c listen_addresses=127.0.0.1 -c unix_socket_directories=%t/biven/{cluster_name}\n",
            "ExecReload=/bin/kill -HUP $MAINPID\n",
            "KillMode=mixed\n",
            "Restart=on-failure\n",
            "RestartSec=2s\n",
            "TimeoutStopSec=120s\n",
            "NoNewPrivileges=yes\n",
            "PrivateTmp=yes\n",
            "ProtectSystem=strict\n",
            "ProtectKernelTunables=yes\n",
            "ProtectKernelModules=yes\n",
            "ProtectControlGroups=yes\n",
            "LockPersonality=yes\n",
            "RestrictSUIDSGID=yes\n",
            "SystemCallArchitectures=native\n",
            "OOMPolicy=stop\n",
            "\n",
            "[Install]\n",
            "WantedBy=default.target\n"
        ),
        cluster_name = input.cluster_name,
        root_image = input.image.image_path.display(),
        root_hash = input.image.root_hash,
        root_hash_signature = ro_hash_sig,
        root_verity = verity_data,
        config_dir = input.config_dir.display(),
        port = input.port,
        pg_bin_dir = input.image.pg_bin_dir,
    );

    Ok(RenderedUnit { unit_name, text })
}

pub fn unit_name_for_cluster(cluster_name: &str) -> String {
    format!("biven-{}.service", sanitize_cluster_name(cluster_name))
}

fn sanitize_cluster_name(name: &str) -> String {
    name.chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => ch,
            _ => '-',
        })
        .collect()
}
