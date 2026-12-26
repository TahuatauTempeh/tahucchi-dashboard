// chat service data types

// single conversation message sent to an llm api
#[derive(Clone, Debug)]
pub struct ChatMessage {
    // speaker role ("system", "user", or "assistant")
    pub role: String,
    // plain text content of the message
    pub content: String,
}

// normalized reply returned by groq, openrouter, or local ollama
#[derive(Clone, Debug)]
pub struct ChatReplyResult {
    // assistant response text
    pub reply: String,
    // provider name ("groq", "openrouter", or "ollama")
    pub provider: String,
    // model identifier that answered the request
    pub model: String,
    // input prompt tokens consumed
    pub prompt_tokens: i64,
    // output completion tokens generated
    pub completion_tokens: i64,
    // total wall-clock latency in milliseconds
    pub elapsed_ms: u64,
}

// inputs needed to dispatch one direct chat request
#[derive(Clone, Debug)]
pub struct ChatRequestConfig {
    // selected chat mode ("cloud" or "local")
    pub chat_mode: String,
    // optional groq api key from .env
    pub groq_api_key: Option<String>,
    // configured groq model name
    pub groq_model: String,
    // optional openrouter api key from .env
    pub openrouter_api_key: Option<String>,
    // configured openrouter model name
    pub openrouter_model: String,
    // configured local ollama model name
    pub ollama_model: String,
    // tahucchi's current active mood
    pub mood: String,
    // remembered creator traits loaded from user_profiles
    pub creator_traits: String,
    // recent chat turns for context
    pub history: Vec<ChatMessage>,
    // newest user message to answer
    pub user_message: String,
}
