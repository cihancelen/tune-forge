-- Create projects table
CREATE TABLE projects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    bpm INTEGER NOT NULL CHECK (bpm >= 60 AND bpm <= 200),
    key TEXT NOT NULL,
    time_signature TEXT NOT NULL DEFAULT '4/4',
    is_public BOOLEAN NOT NULL DEFAULT false,
    parent_project_id UUID REFERENCES projects(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_projects_owner ON projects(owner_id);
CREATE INDEX idx_projects_public ON projects(is_public);
CREATE INDEX idx_projects_created_at ON projects(created_at);
CREATE INDEX idx_projects_parent ON projects(parent_project_id);
