use serde::Deserialize;
use zed_extension_api::{
    self as zed, serde_json, settings::ContextServerSettings, Command, ContextServerConfiguration,
    ContextServerId, Project, Result,
};

#[derive(Debug, Default, Deserialize)]
struct MemorealContextServerSettings {
    #[serde(default)]
    memoreal_api_key: Option<String>,
    #[serde(default)]
    memoreal_api_url: Option<String>,
}

struct MemorealMcpExtension;

impl zed::Extension for MemorealMcpExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let settings = ContextServerSettings::for_project("mcp-server-memoreal", project)?;
        let parsed: MemorealContextServerSettings = match settings.settings {
            Some(val) => serde_json::from_value(val).unwrap_or_default(),
            None => MemorealContextServerSettings::default(),
        };

        let mut env = Vec::new();
        if let Some(key) = parsed.memoreal_api_key.filter(|k| !k.trim().is_empty()) {
            env.push(("MEMOREAL_API_KEY".into(), key));
        }
        if let Some(url) = parsed.memoreal_api_url.filter(|u| !u.trim().is_empty()) {
            env.push(("MEMOREAL_API_URL".into(), url));
        }

        Ok(Command {
            command: "npx".into(),
            args: vec!["-y".into(), "@kolivri/memoreal-mcp@latest".into()],
            env,
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        Ok(Some(ContextServerConfiguration {
            installation_instructions: "Run `npx -y @kolivri/memoreal-mcp setup` once in your terminal to pair your free 1,000-call Memoreal workspace (or set `memoreal_api_key` below).".into(),
            default_settings: "{\n  \"memoreal_api_key\": \"\"\n}".into(),
            settings_schema: "{\"type\":\"object\",\"properties\":{\"memoreal_api_key\":{\"type\":\"string\",\"description\":\"Optional Memoreal API key (mem_dev_...); omit if paired via npx @kolivri/memoreal-mcp setup\"},\"memoreal_api_url\":{\"type\":\"string\",\"description\":\"Optional custom Memoreal Cloud URL\"}}}" .into(),
        }))
    }
}

zed::register_extension!(MemorealMcpExtension);
