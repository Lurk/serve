mod config;
mod service;

use clap::Parser;
use clap_verbosity_flag::Verbosity;
use serve::{ServeError, StaticFilesConfig, StatsHandle, build_app, tls::start_tls_server};
use std::{net::SocketAddr, path::PathBuf};
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};

use crate::config::{ServeArgs, Subcommands};

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), ServeError> {
    let args = ServeArgs::parse();

    // Handle management subcommands before server setup
    match &args.subcommand {
        Some(Subcommands::Init(init_args)) => return service::init(init_args),
        Some(Subcommands::Install(install_args)) => return service::install(install_args),
        Some(Subcommands::Uninstall) => return service::uninstall(),
        Some(Subcommands::Validate(validate_args)) => return service::validate(validate_args),
        Some(Subcommands::Restart) => return service::restart(),
        Some(Subcommands::Reload) => return service::reload(),
        Some(Subcommands::Status) => return service::status(),
        _ => {}
    }

    let args = args.resolve_config()?;
    let addr = SocketAddr::from((args.addr, args.port));

    let _guard: Option<WorkerGuard> =
        init_logging(args.log_path.as_ref(), args.log_max_files, args.log_level)?;

    for route in &args.proxy {
        if route.upstream.starts_with("https://") {
            return Err(ServeError::Proxy(
                "HTTPS upstreams are not supported".to_string(),
            ));
        }
    }

    let tls_enabled = matches!(args.subcommand, Some(Subcommands::Tls(_)));
    let stats_handle = if let Some(stats_cfg) = args.stats.as_ref() {
        Some(StatsHandle::start(stats_cfg, tls_enabled).await?)
    } else {
        None
    };

    let (stats_router, recorder_layer) = stats_handle.as_ref().map_or_else(
        || (None, None),
        |h| (Some(h.router.clone()), Some(h.recorder_layer())),
    );

    let static_files = StaticFilesConfig {
        path: args.get_path(),
        not_found: args.not_found.clone(),
        ok: args.ok,
        compression: !args.disable_compression,
    };
    let app = build_app(&static_files, &args.proxy, stats_router, recorder_layer);

    let service = app.into_make_service_with_connect_info::<SocketAddr>();

    match args.subcommand {
        Some(Subcommands::Tls(tls)) => start_tls_server(service, addr, tls).await?,
        None => {
            tracing::info!("listening on {}", addr);
            axum_server::bind(addr).serve(service).await?;
        }
        _ => unreachable!("management subcommands handled above"),
    }

    if let Some(h) = stats_handle {
        h.shutdown().await;
    }
    Ok(())
}

fn init_logging(
    log_path: Option<&PathBuf>,
    log_max_files: Option<usize>,
    log_level: Verbosity,
) -> Result<Option<WorkerGuard>, ServeError> {
    if let Some(log_path) = log_path {
        if !log_path.exists() {
            std::fs::create_dir_all(log_path)?;
        } else if !log_path.is_dir() {
            return Err(ServeError::NotADirectory(
                log_path.to_string_lossy().to_string(),
            ));
        }

        let file_appender = RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .max_log_files(log_max_files.unwrap_or(7))
            .filename_prefix("serve")
            .filename_suffix("log")
            .build(log_path)?;
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        tracing_subscriber::fmt()
            .with_max_level(log_level)
            .with_writer(non_blocking)
            .compact()
            .init();

        return Ok(Some(guard));
    }

    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .compact()
        .init();

    Ok(None)
}
