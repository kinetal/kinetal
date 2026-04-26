// Agent Runtime Interface (ARI)
//
// ARI provides a pluggable interface for different agent runtimes,
// similar to how Kubernetes CRI allows pluggable container runtimes.
//
// Supported runtimes:
// - Claude Code: Anthropic's Claude Code CLI
// - Code: OpenAI's Code Interpreter
// - OpenClaw: Custom claw-based agent runtime

pub mod claude_code;
pub mod code;
pub mod openclaw;
pub mod service;
pub mod traits;
pub mod types;

pub use service::RuntimeService;
pub use traits::*;
pub use types::*;

// Re-export runtime implementations
pub use claude_code::ClaudeCodeRuntime;
pub use code::CodeRuntime;
pub use openclaw::OpenClawRuntime;
