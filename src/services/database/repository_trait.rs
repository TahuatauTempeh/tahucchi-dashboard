// repository trait shared by postgres and sqlite backends

// import the snapshot domain model returned by reads
use crate::domain::DbSnapshot;

// shared interface so the worker and ui do not care which database engine is active
pub trait BotRepository {
    // fn backendLabel(&self) -> &'static str
    // └── returns a short human-readable backend name for status tooltips
    fn backendLabel(&self) -> &'static str;

    // fn fetchSnapshot(&mut self, today_timestamp: f64, week_timestamp: f64) -> Result<DbSnapshot, String>
    // └── reads mood, heartbeat, chats, profiles, worlds, and usage metrics in one pass
    fn fetchSnapshot(&mut self, today_timestamp: f64, week_timestamp: f64) -> Result<DbSnapshot, String>;

    // fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String>
    // └── updates tahucchi's active mood inside bot_state
    fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String>;

    // fn forgiveUser(&mut self, user_id: &str) -> Result<(), String>
    // └── clears an active grudge for the specified user
    fn forgiveUser(&mut self, user_id: &str) -> Result<(), String>;

    // fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String>
    // └── saves the edited traits string for the specified user
    fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String>;

    // fn saveChatTurn(...) -> Result<(), String>
    // └── inserts the user message, assistant reply, and token usage row together
    #[allow(clippy::too_many_arguments)]
    fn saveChatTurn(
        &mut self,
        channel_id: &str,
        user_content: &str,
        assistant_content: &str,
        provider_name: &str,
        model_name: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        timestamp: f64,
    ) -> Result<(), String>;
}
