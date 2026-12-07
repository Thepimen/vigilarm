-- Mini-SIEM Core Schema (Phase 2 foundation)
-- Designed for WAL mode, tamper-evident hash chaining, and hybrid physical+digital correlation.

CREATE TABLE IF NOT EXISTS events (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp   TEXT    NOT NULL,
    source      TEXT    NOT NULL, -- 'system' | 'network' | 'arduino' | 'correlator'
    severity    TEXT    NOT NULL, -- 'info' | 'low' | 'medium' | 'high' | 'critical'
    category    TEXT    NOT NULL, -- e.g. 'startup', 'port_scan', 'unknown_mac', 'motion', 'power_fail'
    zone        TEXT,             -- physical zone or network segment
    summary     TEXT    NOT NULL,
    payload     TEXT    NOT NULL DEFAULT '{}',
    prev_hash   TEXT    NOT NULL DEFAULT '',
    event_hash  TEXT    NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_events_timestamp ON events(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_events_severity  ON events(severity);

CREATE TABLE IF NOT EXISTS network_assets (
    mac         TEXT PRIMARY KEY,
    ip          TEXT NOT NULL,
    hostname    TEXT,
    vendor      TEXT,
    trusted     INTEGER NOT NULL DEFAULT 0,
    first_seen  TEXT NOT NULL,
    last_seen   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sensor_zones (
    zone_id     TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    sensor_type TEXT NOT NULL,
    armed       INTEGER NOT NULL DEFAULT 1,
    state       TEXT NOT NULL DEFAULT 'idle',
    updated_at  TEXT NOT NULL
);
