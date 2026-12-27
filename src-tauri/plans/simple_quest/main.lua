local M = {}

function M.get_settings_fields(ctx)
    return {
        {
            id = "title",
            type = "str",
            required = true,
            label = "Название привычки",
            max_length = 100,
        },
        {
            id = "target",
            type = "int",
            required = true,
            label = "Цель в день",
            default = 1,
            min = 1,
            max = 100,
        },
    }
end

function M.on_quest_create(ctx, params)
    local now = ctx.now
    local day = 24 * 60 * 60

    local function iso(ts)
        local msk = ts + 3 * 3600
        return os.date("!%Y-%m-%dT%H:%M:%S", msk) .. "+03:00[Europe/Moscow]"
    end

    return {
        {
            type = "create_quest_state",
            starts_at = iso(now),
            ends_at   = iso(now + day),
            internal  = { streak = 0, best_streak = 0, note = "" },
            fields    = {
                {
                    id = "done",
                    type = "int",
                    required = true,
                    label = "Сделано сегодня",
                    default = 0,
                    min = 0,
                    max = 100,
                },
            },
        },
    }
end

return M