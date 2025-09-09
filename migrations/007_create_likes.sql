-- Create likes table
CREATE TABLE likes (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, project_id)
);

-- Create indexes
CREATE INDEX idx_likes_user ON likes(user_id);
CREATE INDEX idx_likes_project ON likes(project_id);
