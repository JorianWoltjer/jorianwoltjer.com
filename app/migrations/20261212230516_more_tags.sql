INSERT INTO
    tags (name, color)
VALUES
    ('CSP', 'blue'),
    ('DOM Clobbering', 'yellow'),
    ('Prototype Pollution', 'yellow'),
    ('CSRF', 'green'),
    ('Caching', 'blue'),
    ('Command Injection', 'red'),
    ('Client-Side', 'blue'),
    ('Server-Side', 'green'),
    ('HTML', 'red'),
    ('0-day', 'red')
ON CONFLICT (name) DO NOTHING;
