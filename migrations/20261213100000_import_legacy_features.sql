INSERT INTO feature_event (id, feature_id, user_id, event, payload)
SELECT
    encode(
        set_bit(
            set_bit(
                overlay(
                    uuid_send(gen_random_uuid())
                    PLACING substring(int8send((extract(epoch FROM clock_timestamp()) * 1000)::BIGINT) FROM 3)
                    FROM 1 FOR 6
                ),
                52, 1
            ),
            53, 1
        ),
        'hex'
    )::UUID,
    f.id,
    NULL,
    'ImportLegacyFeature',
    jsonb_build_object(
        'folderId', f.path_id,
        'title', f.title,
        'slug', f.slug,
        'description', f.description,
        'status', f.status::TEXT,
        'tagIds', COALESCE((
            SELECT jsonb_agg(ft.tag_id ORDER BY t.name)
            FROM feature_tag ft
            JOIN tag t ON t.id = ft.tag_id
            WHERE ft.feature_id = f.id
        ), '[]'::JSONB),
        'issues', COALESCE((
            SELECT jsonb_agg(
                jsonb_build_object('issueId', i.id, 'issueTracker', i.issue_tracker, 'link', i.link)
                ORDER BY i.link
            )
            FROM issue i
            WHERE i.feature_id = f.id
        ), '[]'::JSONB),
        'scenarios', COALESCE((
            SELECT jsonb_agg(
                jsonb_build_object(
                    'scenarioId', s.id,
                    'background', s.type = 'background',
                    'title', s.title,
                    'examples', COALESCE((
                        SELECT jsonb_agg(jsonb_build_array(e.key, e.value) ORDER BY e.position)
                        FROM json_each(s.examples) WITH ORDINALITY AS e (key, value, position)
                        WHERE json_typeof(s.examples) = 'object'
                    ), '[]'::JSONB),
                    'tagIds', COALESCE((
                        SELECT jsonb_agg(st.tag_id ORDER BY t.name)
                        FROM scenario_tag st
                        JOIN tag t ON t.id = st.tag_id
                        WHERE st.scenario_id = s.id
                    ), '[]'::JSONB),
                    'steps', COALESCE((
                        SELECT jsonb_agg(
                            jsonb_build_object(
                                'scenarioStepId', ss.id,
                                'stepId', ss.step_id,
                                'adverb', ss.adverb::TEXT,
                                'parameters', COALESCE((
                                    SELECT jsonb_agg(parameter.value ORDER BY parameter.position)
                                    FROM (
                                        SELECT
                                            jsonb_build_object(
                                                'type', 'inline',
                                                'id', isp.id,
                                                'stepPartId', isp.step_part_id,
                                                'content', isp.content
                                            ) AS value,
                                            sp.priority AS position
                                        FROM step_param p
                                        JOIN inline_step_param isp ON isp.id = p.id
                                        JOIN step_part sp ON sp.id = isp.step_part_id
                                        WHERE p.step_id = ss.id
                                        UNION ALL
                                        SELECT
                                            jsonb_build_object(
                                                'type', 'multiline',
                                                'id', msp.id,
                                                'content', msp.content
                                            ),
                                            2147483647
                                        FROM step_param p
                                        JOIN multiline_step_param msp ON msp.id = p.id
                                        WHERE p.step_id = ss.id
                                        UNION ALL
                                        SELECT
                                            jsonb_build_object(
                                                'type', 'table',
                                                'id', tsp.id,
                                                'content', tsp.content,
                                                'headerRow', tsp.header_row,
                                                'headerColumn', tsp.header_column
                                            ),
                                            2147483647
                                        FROM step_param p
                                        JOIN table_step_param tsp ON tsp.id = p.id
                                        WHERE p.step_id = ss.id
                                    ) AS parameter
                                ), '[]'::JSONB)
                            )
                            ORDER BY ss.priority
                        )
                        FROM scenario_step ss
                        WHERE ss.scenario_id = s.id AND ss.step_id IS NOT NULL
                    ), '[]'::JSONB)
                )
                ORDER BY s.type <> 'background', s.priority
            )
            FROM scenario s
            WHERE s.feature_id = f.id
        ), '[]'::JSONB)
    )
FROM feature f
WHERE f.path_id IS NOT NULL
    AND NOT EXISTS (SELECT 1 FROM feature_event fe WHERE fe.feature_id = f.id);
