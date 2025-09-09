-- Create tracks table
CREATE TABLE tracks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    track_type TEXT NOT NULL CHECK (track_type IN ('Drums', 'Bass', 'Chords', 'Lead')),
    volume REAL NOT NULL DEFAULT 1.0 CHECK (volume >= 0.0 AND volume <= 2.0),
    pan REAL NOT NULL DEFAULT 0.0 CHECK (pan >= -1.0 AND pan <= 1.0),
    mute BOOLEAN NOT NULL DEFAULT false,
    solo BOOLEAN NOT NULL DEFAULT false,
    order_index INTEGER NOT NULL DEFAULT 0
);

-- Create indexes
CREATE INDEX idx_tracks_project ON tracks(project_id);
CREATE INDEX idx_tracks_order ON tracks(project_id, order_index);
