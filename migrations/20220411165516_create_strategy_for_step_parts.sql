CREATE TYPE step_part_strategy AS ENUM ('free', 'choices');
ALTER TABLE step_part ADD strategy step_part_strategy DEFAULT NULL;
ALTER TABLE step_part ADD choices JSON DEFAULT NULL;
UPDATE step_part SET strategy = 'free' WHERE type = 'param';
