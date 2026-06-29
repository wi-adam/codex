use super::agent;
use crate::memory_root;
use codex_model_provider::create_model_provider;
use codex_protocol::protocol::NetworkAccess;
use codex_protocol::protocol::SandboxPolicy;
use core_test_support::responses::start_mock_server;
use core_test_support::test_codex::test_codex;
use pretty_assertions::assert_eq;
use std::sync::Arc;
use tempfile::TempDir;

#[tokio::test]
async fn agent_config_preserves_danger_full_access_sandbox() -> anyhow::Result<()> {
    let server = start_mock_server().await;
    let home = Arc::new(TempDir::new()?);
    let test = test_codex()
        .with_home(Arc::clone(&home))
        .with_config(|config| {
            config
                .set_legacy_sandbox_policy(SandboxPolicy::DangerFullAccess)
                .expect("test config should allow sandbox update");
        })
        .build(&server)
        .await?;
    let provider = create_model_provider(
        test.config.model_provider.clone(),
        Some(test.thread_manager.auth_manager()),
    );

    let agent_config =
        agent::get_config(&test.config, provider.as_ref()).expect("agent config should be created");
    let root = memory_root(&test.config.codex_home);

    assert_eq!(agent_config.cwd, root);
    assert_eq!(agent_config.workspace_roots, vec![root]);
    assert_eq!(
        agent_config.legacy_sandbox_policy(),
        SandboxPolicy::DangerFullAccess
    );

    test.codex.shutdown_and_wait().await?;
    Ok(())
}

#[tokio::test]
async fn agent_config_preserves_external_sandbox() -> anyhow::Result<()> {
    let server = start_mock_server().await;
    let home = Arc::new(TempDir::new()?);
    let test = test_codex()
        .with_home(Arc::clone(&home))
        .with_config(|config| {
            config
                .set_legacy_sandbox_policy(SandboxPolicy::ExternalSandbox {
                    network_access: NetworkAccess::Restricted,
                })
                .expect("test config should allow sandbox update");
        })
        .build(&server)
        .await?;
    let provider = create_model_provider(
        test.config.model_provider.clone(),
        Some(test.thread_manager.auth_manager()),
    );

    let agent_config =
        agent::get_config(&test.config, provider.as_ref()).expect("agent config should be created");
    let root = memory_root(&test.config.codex_home);

    assert_eq!(agent_config.cwd, root);
    assert_eq!(agent_config.workspace_roots, vec![root]);
    assert_eq!(
        agent_config.legacy_sandbox_policy(),
        SandboxPolicy::ExternalSandbox {
            network_access: NetworkAccess::Restricted,
        }
    );

    test.codex.shutdown_and_wait().await?;
    Ok(())
}

#[tokio::test]
async fn agent_config_rebinds_workspace_write_roots_to_memory_root() -> anyhow::Result<()> {
    let server = start_mock_server().await;
    let home = Arc::new(TempDir::new()?);
    let test = test_codex().with_home(home).build(&server).await?;
    let provider = create_model_provider(
        test.config.model_provider.clone(),
        Some(test.thread_manager.auth_manager()),
    );

    let agent_config =
        agent::get_config(&test.config, provider.as_ref()).expect("agent config should be created");
    let root = memory_root(&test.config.codex_home);

    assert_eq!(agent_config.cwd, root);
    assert_eq!(agent_config.workspace_roots, vec![root.clone()]);
    assert_eq!(
        agent_config.legacy_sandbox_policy(),
        SandboxPolicy::WorkspaceWrite {
            writable_roots: Vec::new(),
            network_access: false,
            exclude_tmpdir_env_var: true,
            exclude_slash_tmp: true,
        }
    );

    test.codex.shutdown_and_wait().await?;
    Ok(())
}
