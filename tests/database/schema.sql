SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

CREATE EXTENSION IF NOT EXISTS "uuid-ossp" WITH SCHEMA public;

COMMENT ON EXTENSION "uuid-ossp" IS 'generate universally unique identifiers (UUIDs)';

CREATE TYPE public.feature_status AS ENUM (
    'draft',
    'ready_to_dev',
    'live'
);

CREATE TYPE public.param_type AS ENUM (
    'inline',
    'multiline',
    'table'
);

CREATE TYPE public.project_visibility AS ENUM (
    'public',
    'internal',
    'private'
);

CREATE TYPE public.scenario_type AS ENUM (
    'background',
    'outline',
    'regular'
);

CREATE TYPE public.step_adverb AS ENUM (
    'given',
    'when',
    'then',
    'and',
    'but'
);

CREATE TYPE public.step_extra_param_type AS ENUM (
    'none',
    'multiline',
    'table'
);

CREATE TYPE public.step_part_strategy AS ENUM (
    'free',
    'choices',
    'fake_data'
);

CREATE TYPE public.step_part_type AS ENUM (
    'sentence',
    'param'
);

CREATE TYPE public.step_type AS ENUM (
    'given',
    'when',
    'then'
);

SET default_tablespace = '';

SET default_table_access_method = heap;

CREATE TABLE public.app_user (
    id uuid NOT NULL,
    username character varying(255) NOT NULL,
    email character varying(255) NOT NULL,
    password character varying(100) NOT NULL,
    roles json NOT NULL,
    last_reset_password_request timestamp(0) with time zone DEFAULT NULL::timestamp with time zone,
    reset_password_code character varying(50) DEFAULT NULL::character varying
);

COMMENT ON COLUMN public.app_user.id IS '(DC2Type:ulid)';

CREATE TABLE public.domain_association (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    source_entity_id uuid NOT NULL,
    source_name character varying(100) NOT NULL,
    source_cardinality character varying(30) NOT NULL,
    source_position integer DEFAULT 0 NOT NULL,
    target_entity_id uuid NOT NULL,
    target_name character varying(100) NOT NULL,
    target_cardinality character varying(30) NOT NULL,
    target_position integer DEFAULT 0 NOT NULL,
    description text
);

CREATE TABLE public.domain_entity (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    project_id uuid NOT NULL,
    name character varying(255) NOT NULL,
    description text DEFAULT ''::text NOT NULL
);

CREATE TABLE public.domain_fixture (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    project_id uuid NOT NULL,
    entity_id uuid NOT NULL,
    name character varying(255) NOT NULL
);

CREATE TABLE public.domain_fixture_association_value (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    fixture_id uuid NOT NULL,
    association_id uuid NOT NULL,
    target_fixture_id uuid NOT NULL
);

CREATE TABLE public.domain_fixture_property_value (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    fixture_id uuid NOT NULL,
    property_id uuid NOT NULL,
    string_value text,
    integer_value integer,
    decimal_value text,
    boolean_value boolean
);

CREATE TABLE public.domain_property (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    entity_id uuid NOT NULL,
    name character varying(255) NOT NULL,
    description text DEFAULT ''::text NOT NULL,
    "position" integer NOT NULL,
    type character varying(30) NOT NULL,
    nullable boolean DEFAULT false NOT NULL
);

CREATE TABLE public.domain_property_constraint (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    property_id uuid NOT NULL,
    kind character varying(30) NOT NULL,
    string_value text,
    integer_value integer,
    decimal_value numeric(20,6) DEFAULT NULL::numeric,
    format character varying(30) DEFAULT NULL::character varying
);

CREATE TABLE public.feature (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    path_id uuid,
    title character varying(255) NOT NULL,
    description character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    status public.feature_status DEFAULT 'draft'::public.feature_status NOT NULL,
    summary text DEFAULT ''::character varying NOT NULL
);

CREATE TABLE public.feature_tag (
    feature_id uuid NOT NULL,
    tag_id uuid NOT NULL
);

CREATE TABLE public.inline_step_param (
    content character varying(255) NOT NULL,
    id uuid NOT NULL,
    step_part_id uuid
);

CREATE TABLE public.issue (
    id uuid NOT NULL,
    feature_id uuid NOT NULL,
    link character varying(256) NOT NULL,
    issue_tracker character varying(255) NOT NULL
);

CREATE TABLE public.multiline_step_param (
    content text NOT NULL,
    id uuid NOT NULL
);

CREATE TABLE public.organization (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    name character varying(255) NOT NULL,
    slug character varying(255) NOT NULL
);

CREATE TABLE public.organization_issue_tracker_configuration (
    issue_tracker character varying(255) NOT NULL,
    organization_id uuid NOT NULL,
    access_token character varying(256) NOT NULL,
    id uuid NOT NULL,
    api_url character varying(255) NOT NULL,
    user_identifier character varying(255) NOT NULL
);

CREATE TABLE public.organization_user (
    organization_id uuid NOT NULL,
    user_id uuid NOT NULL,
    permissions json NOT NULL
);

COMMENT ON COLUMN public.organization_user.user_id IS '(DC2Type:ulid)';

CREATE TABLE public.path (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    parent_id uuid,
    path character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    summary text DEFAULT ''::text NOT NULL
);

CREATE TABLE public.project (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    root_path_id uuid,
    title character varying(255) NOT NULL,
    visibility public.project_visibility NOT NULL,
    organization_id uuid,
    slug character varying(255) NOT NULL
);

CREATE TABLE public.project_user (
    project_id uuid NOT NULL,
    user_id uuid NOT NULL,
    permissions json NOT NULL,
    token text DEFAULT ''::text NOT NULL
);

COMMENT ON COLUMN public.project_user.user_id IS '(DC2Type:ulid)';

CREATE TABLE public.scenario (
    feature_id uuid,
    type public.scenario_type NOT NULL,
    title character varying(255) NOT NULL,
    examples json,
    priority integer DEFAULT 0 NOT NULL,
    id uuid NOT NULL
);

CREATE TABLE public.scenario_step (
    adverb public.step_adverb NOT NULL,
    priority integer NOT NULL,
    id uuid NOT NULL,
    step_id uuid,
    scenario_id uuid
);

CREATE TABLE public.scenario_tag (
    tag_id uuid NOT NULL,
    scenario_id uuid NOT NULL
);

CREATE TABLE public.step (
    type public.step_type NOT NULL,
    project_id uuid NOT NULL,
    extra_param_type public.step_extra_param_type NOT NULL,
    extra_param_template json,
    id uuid NOT NULL
);

CREATE TABLE public.step_param (
    type public.param_type NOT NULL,
    id uuid NOT NULL,
    step_id uuid
);

CREATE TABLE public.step_part (
    type public.step_part_type NOT NULL,
    content character varying(255) NOT NULL,
    priority integer NOT NULL,
    strategy public.step_part_strategy,
    choices json,
    id uuid NOT NULL,
    step_id uuid,
    fake_data_type character varying(255) DEFAULT NULL::character varying
);

CREATE TABLE public.step_tag (
    tag_id uuid NOT NULL,
    step_id uuid NOT NULL
);

CREATE TABLE public.table_step_param (
    content json NOT NULL,
    header_column boolean DEFAULT false NOT NULL,
    header_row boolean DEFAULT false NOT NULL,
    id uuid NOT NULL
);

CREATE TABLE public.tag (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    project_id uuid NOT NULL,
    name character varying(50) NOT NULL,
    color character varying(7) NOT NULL
);

ALTER TABLE ONLY public.app_user
    ADD CONSTRAINT app_user_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_association
    ADD CONSTRAINT domain_association_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_entity
    ADD CONSTRAINT domain_entity_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_fixture_association_value
    ADD CONSTRAINT domain_fixture_association_value_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_fixture
    ADD CONSTRAINT domain_fixture_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_fixture_property_value
    ADD CONSTRAINT domain_fixture_property_value_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_property_constraint
    ADD CONSTRAINT domain_property_constraint_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.domain_property
    ADD CONSTRAINT domain_property_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.feature
    ADD CONSTRAINT feature_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.feature_tag
    ADD CONSTRAINT feature_tag_pkey PRIMARY KEY (feature_id, tag_id);

ALTER TABLE ONLY public.inline_step_param
    ADD CONSTRAINT inline_step_param_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.issue
    ADD CONSTRAINT issue_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.multiline_step_param
    ADD CONSTRAINT multiline_step_param_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.organization_issue_tracker_configuration
    ADD CONSTRAINT organization_issue_tracker_configuration_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.organization
    ADD CONSTRAINT organization_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.organization_user
    ADD CONSTRAINT organization_user_pkey PRIMARY KEY (organization_id, user_id);

ALTER TABLE ONLY public.path
    ADD CONSTRAINT path_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.project
    ADD CONSTRAINT project_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.project_user
    ADD CONSTRAINT project_user_pkey PRIMARY KEY (project_id, user_id);

ALTER TABLE ONLY public.scenario
    ADD CONSTRAINT scenario_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.scenario_step
    ADD CONSTRAINT scenario_step_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.scenario_tag
    ADD CONSTRAINT scenario_tag_pkey PRIMARY KEY (scenario_id, tag_id);

ALTER TABLE ONLY public.step_param
    ADD CONSTRAINT step_param_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.step_part
    ADD CONSTRAINT step_part_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.step
    ADD CONSTRAINT step_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.step_tag
    ADD CONSTRAINT step_tag_pkey PRIMARY KEY (step_id, tag_id);

ALTER TABLE ONLY public.table_step_param
    ADD CONSTRAINT table_step_param_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.tag
    ADD CONSTRAINT tag_pkey PRIMARY KEY (id);

CREATE INDEX idx_12ad233e60e4b879 ON public.issue USING btree (feature_id);

CREATE INDEX idx_1fd77566d96c566b ON public.feature USING btree (path_id);

CREATE INDEX idx_2fb3d0ee32c8a3de ON public.project USING btree (organization_id);

CREATE INDEX idx_2fb3d0ee989d9b62 ON public.project USING btree (slug);

CREATE INDEX idx_389b783166d1f9c ON public.tag USING btree (project_id);

CREATE INDEX idx_3e45c8d860e4b879 ON public.scenario USING btree (feature_id);

CREATE INDEX idx_41e4f23060e4b879 ON public.feature_tag USING btree (feature_id);

CREATE INDEX idx_41e4f230bad26311 ON public.feature_tag USING btree (tag_id);

CREATE INDEX idx_7ed15e1cbad26311 ON public.scenario_tag USING btree (tag_id);

CREATE INDEX idx_88bdf3e9b6feb38c ON public.app_user USING btree (reset_password_code);

CREATE INDEX idx_88bdf3e9e7927c74 ON public.app_user USING btree (email);

CREATE INDEX idx_88bdf3e9f85e0677 ON public.app_user USING btree (username);

CREATE INDEX idx_9197b261bad26311 ON public.step_tag USING btree (tag_id);

CREATE INDEX idx_b4021e51166d1f9c ON public.project_user USING btree (project_id);

CREATE INDEX idx_b4021e515f37a13b ON public.project_user USING btree (token);

CREATE INDEX idx_b4021e51a76ed395 ON public.project_user USING btree (user_id);

CREATE INDEX idx_b49ae8d432c8a3de ON public.organization_user USING btree (organization_id);

CREATE INDEX idx_b49ae8d4a76ed395 ON public.organization_user USING btree (user_id);

CREATE INDEX idx_b548b0f727aca70 ON public.path USING btree (parent_id);

CREATE INDEX idx_c17d40932c8a3de ON public.organization_issue_tracker_configuration USING btree (organization_id);

CREATE INDEX idx_c1ee637c989d9b62 ON public.organization USING btree (slug);

CREATE INDEX idx_domain_association_source_entity ON public.domain_association USING btree (source_entity_id);

CREATE INDEX idx_domain_association_target_entity ON public.domain_association USING btree (target_entity_id);

CREATE INDEX idx_domain_entity_project ON public.domain_entity USING btree (project_id);

CREATE INDEX idx_domain_fixture_association_value_association ON public.domain_fixture_association_value USING btree (association_id);

CREATE INDEX idx_domain_fixture_association_value_fixture ON public.domain_fixture_association_value USING btree (fixture_id);

CREATE INDEX idx_domain_fixture_association_value_target ON public.domain_fixture_association_value USING btree (target_fixture_id);

CREATE INDEX idx_domain_fixture_entity ON public.domain_fixture USING btree (entity_id);

CREATE INDEX idx_domain_fixture_project ON public.domain_fixture USING btree (project_id);

CREATE INDEX idx_domain_fixture_property_value_fixture ON public.domain_fixture_property_value USING btree (fixture_id);

CREATE INDEX idx_domain_fixture_property_value_property ON public.domain_fixture_property_value USING btree (property_id);

CREATE INDEX idx_domain_property_constraint_property ON public.domain_property_constraint USING btree (property_id);

CREATE INDEX idx_domain_property_entity ON public.domain_property USING btree (entity_id);

CREATE UNIQUE INDEX uniq_1fd77566989d9b62d96c566b ON public.feature USING btree (slug, path_id);

CREATE UNIQUE INDEX uniq_2fb3d0ee352d1ea1 ON public.project USING btree (root_path_id);

CREATE UNIQUE INDEX uniq_b548b0f989d9b62727aca70 ON public.path USING btree (slug, parent_id);

CREATE UNIQUE INDEX uniq_c17d40932c8a3de99b6f4e ON public.organization_issue_tracker_configuration USING btree (organization_id, issue_tracker);

CREATE UNIQUE INDEX uniq_c1ee637c989d9b62 ON public.organization USING btree (slug);

CREATE UNIQUE INDEX uniq_domain_association_source_name ON public.domain_association USING btree (source_entity_id, source_name);

CREATE UNIQUE INDEX uniq_domain_entity_project_name ON public.domain_entity USING btree (project_id, name);

CREATE UNIQUE INDEX uniq_domain_fixture_association_value ON public.domain_fixture_association_value USING btree (fixture_id, association_id, target_fixture_id);

CREATE UNIQUE INDEX uniq_domain_fixture_entity_name ON public.domain_fixture USING btree (entity_id, name);

CREATE UNIQUE INDEX uniq_domain_fixture_property_value ON public.domain_fixture_property_value USING btree (fixture_id, property_id);

CREATE UNIQUE INDEX uniq_domain_property_constraint_kind ON public.domain_property_constraint USING btree (property_id, kind);

CREATE UNIQUE INDEX uniq_domain_property_entity_name ON public.domain_property USING btree (entity_id, name);

CREATE UNIQUE INDEX uniq_project_slug ON public.project USING btree (COALESCE(organization_id, '00000000-0000-0000-0000-000000000000'::uuid), slug);

ALTER TABLE ONLY public.issue
    ADD CONSTRAINT fk_12ad233e60e4b879 FOREIGN KEY (feature_id) REFERENCES public.feature(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.inline_step_param
    ADD CONSTRAINT fk_13cfc238bf396750 FOREIGN KEY (id) REFERENCES public.step_param(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.inline_step_param
    ADD CONSTRAINT fk_13cfc238fc1ecd03 FOREIGN KEY (step_part_id) REFERENCES public.step_part(id);

ALTER TABLE ONLY public.feature
    ADD CONSTRAINT fk_1fd77566d96c566b FOREIGN KEY (path_id) REFERENCES public.path(id);

ALTER TABLE ONLY public.scenario_step
    ADD CONSTRAINT fk_2374280073b21e9c FOREIGN KEY (step_id) REFERENCES public.step(id);

ALTER TABLE ONLY public.scenario_step
    ADD CONSTRAINT fk_23742800e04e49df FOREIGN KEY (scenario_id) REFERENCES public.scenario(id);

ALTER TABLE ONLY public.project
    ADD CONSTRAINT fk_2fb3d0ee32c8a3de FOREIGN KEY (organization_id) REFERENCES public.organization(id);

ALTER TABLE ONLY public.project
    ADD CONSTRAINT fk_2fb3d0ee352d1ea1 FOREIGN KEY (root_path_id) REFERENCES public.path(id);

ALTER TABLE ONLY public.tag
    ADD CONSTRAINT fk_389b783166d1f9c FOREIGN KEY (project_id) REFERENCES public.project(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.scenario
    ADD CONSTRAINT fk_3e45c8d860e4b879 FOREIGN KEY (feature_id) REFERENCES public.feature(id);

ALTER TABLE ONLY public.feature_tag
    ADD CONSTRAINT fk_41e4f23060e4b879 FOREIGN KEY (feature_id) REFERENCES public.feature(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.feature_tag
    ADD CONSTRAINT fk_41e4f230bad26311 FOREIGN KEY (tag_id) REFERENCES public.tag(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.step
    ADD CONSTRAINT fk_43b9fe3c166d1f9c FOREIGN KEY (project_id) REFERENCES public.project(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.step_part
    ADD CONSTRAINT fk_799ed9773b21e9c FOREIGN KEY (step_id) REFERENCES public.step(id);

ALTER TABLE ONLY public.scenario_tag
    ADD CONSTRAINT fk_7ed15e1cbad26311 FOREIGN KEY (tag_id) REFERENCES public.tag(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.scenario_tag
    ADD CONSTRAINT fk_7ed15e1ce04e49df FOREIGN KEY (scenario_id) REFERENCES public.scenario(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.step_tag
    ADD CONSTRAINT fk_9197b26173b21e9c FOREIGN KEY (step_id) REFERENCES public.step(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.step_tag
    ADD CONSTRAINT fk_9197b261bad26311 FOREIGN KEY (tag_id) REFERENCES public.tag(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.multiline_step_param
    ADD CONSTRAINT fk_9c00174bf396750 FOREIGN KEY (id) REFERENCES public.step_param(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.project_user
    ADD CONSTRAINT fk_b4021e51166d1f9c FOREIGN KEY (project_id) REFERENCES public.project(id);

ALTER TABLE ONLY public.project_user
    ADD CONSTRAINT fk_b4021e51a76ed395 FOREIGN KEY (user_id) REFERENCES public.app_user(id);

ALTER TABLE ONLY public.organization_user
    ADD CONSTRAINT fk_b49ae8d432c8a3de FOREIGN KEY (organization_id) REFERENCES public.organization(id);

ALTER TABLE ONLY public.organization_user
    ADD CONSTRAINT fk_b49ae8d4a76ed395 FOREIGN KEY (user_id) REFERENCES public.app_user(id);

ALTER TABLE ONLY public.path
    ADD CONSTRAINT fk_b548b0f727aca70 FOREIGN KEY (parent_id) REFERENCES public.path(id);

ALTER TABLE ONLY public.step_param
    ADD CONSTRAINT fk_b8d88b7673b21e9c FOREIGN KEY (step_id) REFERENCES public.scenario_step(id);

ALTER TABLE ONLY public.organization_issue_tracker_configuration
    ADD CONSTRAINT fk_c17d40932c8a3de FOREIGN KEY (organization_id) REFERENCES public.organization(id);

ALTER TABLE ONLY public.domain_association
    ADD CONSTRAINT fk_domain_association_source_entity FOREIGN KEY (source_entity_id) REFERENCES public.domain_entity(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_association
    ADD CONSTRAINT fk_domain_association_target_entity FOREIGN KEY (target_entity_id) REFERENCES public.domain_entity(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_entity
    ADD CONSTRAINT fk_domain_entity_project FOREIGN KEY (project_id) REFERENCES public.project(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_fixture_association_value
    ADD CONSTRAINT fk_domain_fixture_association_value_association FOREIGN KEY (association_id) REFERENCES public.domain_association(id);

ALTER TABLE ONLY public.domain_fixture_association_value
    ADD CONSTRAINT fk_domain_fixture_association_value_fixture FOREIGN KEY (fixture_id) REFERENCES public.domain_fixture(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_fixture_association_value
    ADD CONSTRAINT fk_domain_fixture_association_value_target FOREIGN KEY (target_fixture_id) REFERENCES public.domain_fixture(id);

ALTER TABLE ONLY public.domain_fixture
    ADD CONSTRAINT fk_domain_fixture_entity FOREIGN KEY (entity_id) REFERENCES public.domain_entity(id);

ALTER TABLE ONLY public.domain_fixture
    ADD CONSTRAINT fk_domain_fixture_project FOREIGN KEY (project_id) REFERENCES public.project(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_fixture_property_value
    ADD CONSTRAINT fk_domain_fixture_property_value_fixture FOREIGN KEY (fixture_id) REFERENCES public.domain_fixture(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_fixture_property_value
    ADD CONSTRAINT fk_domain_fixture_property_value_property FOREIGN KEY (property_id) REFERENCES public.domain_property(id);

ALTER TABLE ONLY public.domain_property_constraint
    ADD CONSTRAINT fk_domain_property_constraint_property FOREIGN KEY (property_id) REFERENCES public.domain_property(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.domain_property
    ADD CONSTRAINT fk_domain_property_entity FOREIGN KEY (entity_id) REFERENCES public.domain_entity(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.table_step_param
    ADD CONSTRAINT fk_e536d31bbf396750 FOREIGN KEY (id) REFERENCES public.step_param(id) ON DELETE CASCADE;
