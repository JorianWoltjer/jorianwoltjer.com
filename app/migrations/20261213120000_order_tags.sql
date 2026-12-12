ALTER TABLE post_tags
DROP CONSTRAINT post_tags_tag_id_fkey,
ADD CONSTRAINT post_tags_tag_id_fkey
    FOREIGN KEY (tag_id) REFERENCES tags (id)
    ON UPDATE CASCADE ON DELETE CASCADE;

-- Use negative IDs first so that swapping two existing IDs cannot conflict.
UPDATE tags
SET id = -array_position(
    ARRAY[
        'Miscellaneous',
        'Web',
        'Scripting',
        'Forensics',
        'Reversing',
        'Binary Exploitation',
        'Crypto',
        'Hardware',
        'Mobile',
        'Game Hacking',
        'OSINT',
        'Social Engineering',
        'Client-Side',
        'Server-Side',
        'Linux',
        'Windows',
        'XSS',
        'Encoding',
        'Filter Bypass',
        'Race Condition',
        'Deserialization',
        'RCE',
        'Command Injection',
        'SQL Injection',
        'HTML',
        'CSS',
        'LFI',
        'SSRF',
        'XXE',
        'SSTI',
        'XS-Leak',
        'CSRF',
        'CSP',
        'Prototype Pollution',
        'DOM Clobbering',
        'Caching',
        'AES',
        'RSA',
        'XOR',
        'Unintended',
        '0-day'
    ],
    name
);

UPDATE tags
SET id = -id;

SELECT setval(
    pg_get_serial_sequence('tags', 'id'),
    (SELECT MAX(id) FROM tags)
);
