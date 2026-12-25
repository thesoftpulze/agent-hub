use agent_core::Error;

/// Agent Hub's messages are written for its user, so they are always shown.
pub fn shown(error: Error) -> laravel::Error {
    let status = match error {
        Error::AgentNotFound(_) | Error::UnknownSkill { .. } | Error::UnknownMcpServer { .. } => {
            404
        }
        Error::AgentExists(_)
        | Error::AgentStopped(_)
        | Error::BusyElsewhere(_)
        | Error::NotWaiting => 409,
        Error::InvalidName(_)
        | Error::InvalidWorkspace(_)
        | Error::InvalidFile { .. }
        | Error::MainAgentLimits => 422,
        _ => 500,
    };
    laravel::abort_with(status, error.to_string())
}
