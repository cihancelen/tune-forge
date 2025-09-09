-- Create clips table
CREATE TABLE clips (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    track_id UUID NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    start_bar INTEGER NOT NULL CHECK (start_bar >= 0),
    length_bars INTEGER NOT NULL CHECK (length_bars > 0),
    pattern_json JSONB NOT NULL
);

-- Create indexes
CREATE INDEX idx_clips_track ON clips(track_id);
CREATE INDEX idx_clips_start ON clips(track_id, start_bar);
