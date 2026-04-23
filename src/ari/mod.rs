// Agent Runtime Interface (ARI)
//
// ARI provides a pluggable interface for different agent runtimes,
// similar to how Kubernetes CRI allows pluggable container runtimes.
//
// Supported runtimes:
// - Claude Code: Anthropic's Claude Code CLI
// - Code: OpenAI's Code Interpreter
// - OpenClaw: Custom claw-based agent runtime

pub mod types;
pub mod traits;
pub mod service;
pub mod claude_code;
pub mod code;
pub mod openclaw;

pub use types::*;
pub use traits::*;
pub use service::RuntimeService;

// Re-export runtime implementations
pub use claude_code::ClaudeCodeRuntime;
pub use code::CodeRuntime;
pub use openclaw::OpenClawRuntime;
