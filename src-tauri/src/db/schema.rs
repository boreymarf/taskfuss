// @generated automatically by Diesel CLI.

diesel::table! {
    quest_states (uuid) {
        uuid -> Text,
        quest_uuid -> Text,
        internal -> Text,
        fields -> Text,
        starts_at_ms -> Nullable<BigInt>,
        starts_at_tz -> Nullable<Text>,
        ends_at_ms -> Nullable<BigInt>,
        ends_at_tz -> Nullable<Text>,
        created_at_ms -> BigInt,
        updated_at_ms -> BigInt,
    }
}

diesel::table! {
    quests (uuid) {
        uuid -> Text,
        plan_id -> Text,
        created_at_ms -> BigInt,
        updated_at_ms -> BigInt,
    }
}

diesel::table! {
    records (uuid) {
        uuid -> Text,
        state_uuid -> Text,
        field_id -> Text,
        author -> Text,
        data -> Text,
        created_at_ms -> BigInt,
    }
}

diesel::table! {
    sessions (id) {
        id -> Integer,
        started_at_ms -> BigInt,
    }
}

diesel::joinable!(quest_states -> quests (quest_uuid));
diesel::joinable!(records -> quest_states (state_uuid));

diesel::allow_tables_to_appear_in_same_query!(quest_states, quests, records, sessions,);
