ALTER TYPE step_part_strategy ADD VALUE 'fixture_element';
ALTER TABLE step_part ADD fixture_element JSON DEFAULT NULL;
