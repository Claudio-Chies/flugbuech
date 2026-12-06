-- Glider check interval (in months). NULL means no check tracking.
ALTER TABLE gliders
    ADD COLUMN check_interval_months INTEGER CHECK (check_interval_months > 0);

-- Glider checks (trim / porosity / line check)
CREATE TABLE glider_checks (
    id SERIAL PRIMARY KEY,
    glider_id INTEGER NOT NULL REFERENCES gliders(id) ON DELETE CASCADE,
    -- Date of the check
    date DATE NOT NULL,
    -- What was done
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX glider_checks_glider_id_idx ON glider_checks(glider_id);

-- PDF test reports for glider checks
CREATE TABLE glider_check_reports (
    check_id INTEGER PRIMARY KEY REFERENCES glider_checks(id) ON DELETE CASCADE,
    data BYTEA NOT NULL
);

-- Reserve parachutes
CREATE TABLE reserves (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    manufacturer VARCHAR NOT NULL,
    model VARCHAR NOT NULL,
    -- Serial number of the reserve
    serial_number TEXT,
    -- Harness the reserve is mounted in (free text)
    harness TEXT,
    -- When was the reserve acquired?
    since DATE,
    -- When was the reserve retired?
    until DATE,
    comment TEXT,
    -- Repack interval (in months). NULL means no repack tracking.
    repack_interval_months INTEGER DEFAULT 12 CHECK (repack_interval_months > 0)
);
CREATE INDEX reserves_user_id_idx ON reserves(user_id);

-- Reserve repacks
CREATE TABLE reserve_repacks (
    id SERIAL PRIMARY KEY,
    reserve_id INTEGER NOT NULL REFERENCES reserves(id) ON DELETE CASCADE,
    -- Date of the repack
    date DATE NOT NULL,
    -- What was done / who packed it
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX reserve_repacks_reserve_id_idx ON reserve_repacks(reserve_id);

-- PDF repack protocols
CREATE TABLE reserve_repack_reports (
    repack_id INTEGER PRIMARY KEY REFERENCES reserve_repacks(id) ON DELETE CASCADE,
    data BYTEA NOT NULL
);
