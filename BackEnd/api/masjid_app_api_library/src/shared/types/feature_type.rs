use std::fmt::Display;

const ASK_IMAM: &'static str = "ask-imam";
const EVENTS: &'static str = "events";
const FEEDBACK: &'static str = "feedback";
const PRAYER_TIMES: &'static str = "prayer-times";
const USER_AUTHENTICATION: &'static str = "user-authentication";

pub enum FeatureType {
    AskImam,
    Events,
    Feedback,
    PrayerTimes,
    UserAuthentication,
}

impl Display for FeatureType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let feature_type_str = match self {
            FeatureType::AskImam => ASK_IMAM,
            FeatureType::Events => EVENTS,
            FeatureType::Feedback => FEEDBACK,
            FeatureType::PrayerTimes => PRAYER_TIMES,
            FeatureType::UserAuthentication => USER_AUTHENTICATION,
        };
        write!(f, "{}", feature_type_str)
    }
}
