-- Create presets table
CREATE TABLE presets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    data_json JSONB NOT NULL,
    price_cents INTEGER NOT NULL DEFAULT 0 CHECK (price_cents >= 0),
    is_listed BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_presets_owner ON presets(owner_id);
CREATE INDEX idx_presets_listed ON presets(is_listed);
CREATE INDEX idx_presets_category ON presets(category);
CREATE INDEX idx_presets_created_at ON presets(created_at);
