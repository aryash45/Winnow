CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE signals (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    source TEXT NOT NULL CHECK (source IN ('manual', 'github_release')),
    kind TEXT NOT NULL CHECK (
        kind IN (
            'new_release',
            'feature_update',
            'breaking_change',
            'bug_fix',
            'security_update',
            'deprecation',
            'performance_change'
        )
    ),
    title TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 500),
    body TEXT NOT NULL CHECK (char_length(body) BETWEEN 1 AND 50000),
    repository TEXT,
    version TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX signals_organization_created_at_idx
    ON signals (organization_id, created_at DESC);
