INSERT INTO roles(id,name,description) VALUES
    (1,'Super Admin','Pemilik akses penuh. Role sistem yang dilindungi.'),
    (2,'Teknisi','Role awal untuk tim IT. Atur akses sesuai tanggung jawab.'),
    (3,'Pembaca','Role awal dengan akses baca ringkasan.')
ON CONFLICT(id) DO NOTHING;

INSERT INTO menus(id,name,path,section,position,system) VALUES
    (1,'Ringkasan','/','Workspace',10,true),
    (2,'Master User','/users','Administrasi',20,true),
    (3,'Master Role','/roles','Administrasi',30,true),
    (4,'Master Menu','/menus','Administrasi',40,true)
ON CONFLICT(id) DO NOTHING;

INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit)
SELECT r.id,m.id,m.id=1,m.id=1,false
FROM roles r CROSS JOIN menus m
WHERE r.id IN (2,3) AND m.id IN (1,2,3,4)
ON CONFLICT(role_id,menu_id) DO NOTHING;

SELECT setval(pg_get_serial_sequence('roles','id'),
    GREATEST((SELECT MAX(id) FROM roles),(SELECT last_value FROM roles_id_seq)));
SELECT setval(pg_get_serial_sequence('menus','id'),
    GREATEST((SELECT MAX(id) FROM menus),(SELECT last_value FROM menus_id_seq)));

INSERT INTO schema_migrations(version) VALUES(2) ON CONFLICT(version) DO NOTHING;
