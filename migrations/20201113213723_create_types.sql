CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE TYPE step_part_type AS ENUM ('sentence', 'param');
CREATE TYPE step_type AS ENUM ('given', 'when', 'then');
CREATE TYPE step_adverb AS ENUM ('given', 'when', 'then', 'and', 'but');
CREATE TYPE param_type AS ENUM ('inline', 'multiline', 'table');
CREATE TYPE step_extra_param_type AS ENUM ('none', 'multiline', 'table');
CREATE TYPE scenario_type AS ENUM ('background', 'outline', 'regular');
CREATE TYPE project_visibility AS ENUM ('public', 'internal', 'private');
CREATE TYPE feature_status AS ENUM ('draft', 'ready_to_dev', 'live');
