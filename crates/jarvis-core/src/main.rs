use std::env;
use std::process::ExitCode;

use jarvis_core::{CoreConfig, CoreServer, SERVICE_NAME, check_health};
use jarvis_protocol::PROTOCOL_VERSION;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let healthcheck = match (args.next(), args.next()) {
        (None, None) => false,
        (Some(arg), None) if arg == "--healthcheck" => true,
        _ => {
            eprintln!("usage: {SERVICE_NAME} [--healthcheck]");
            return ExitCode::FAILURE;
        }
    };

    let config = match CoreConfig::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("{SERVICE_NAME} configuration error: {err}");
            return ExitCode::FAILURE;
        }
    };

    if healthcheck {
        let target = config.healthcheck_addr();
        return match check_health(&target) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{SERVICE_NAME} healthcheck failed: {err}");
                ExitCode::FAILURE
            }
        };
    }

    let server = match CoreServer::bind(&config) {
        Ok(server) => server,
        Err(err) => {
            eprintln!(
                "{SERVICE_NAME} failed to bind {}: {err}",
                config.bind_addr()
            );
            return ExitCode::FAILURE;
        }
    };

    let bound_addr = match server.local_addr() {
        Ok(addr) => addr.to_string(),
        Err(_) => config.bind_addr(),
    };
    println!("{SERVICE_NAME} listening on http://{bound_addr} (protocol v{PROTOCOL_VERSION})");

    match server.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{SERVICE_NAME} server error: {err}");
            ExitCode::FAILURE
        }
    }
}
