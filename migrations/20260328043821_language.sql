-- Add migration script here
-- Use an ENUM for categories to ensure data integrity and easier filtering
CREATE TYPE category AS ENUM ('ci', 'output', 'textbooko', 'anki', 'milestone');
-- adding future jp support
CREATE TYPE subcategory AS ENUM ('reading', 'listening', 'writing', 'speaking', 'vocab', 'rtk', 'other');

CREATE TABLE IF NOT EXISTS session_log (
    id SERIAL PRIMARY KEY,
    -- 'kr', 'cn', 'jp'
    language_code VARCHAR(10) NOT NULL,
    
    category category NOT NULL,
    subcategory subcategory DEFAULT 'other',

    duration_minutes INTEGER NOT NULL DEFAULT 0,
    
    content TEXT,
    
    metadata JSONB,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create an index on language and category for fast graphing/stats
CREATE INDEX idx_language_category ON session_log (language_code, category);
CREATE INDEX idx_created_at ON session_log (created_at);