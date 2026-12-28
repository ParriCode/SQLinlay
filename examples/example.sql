/*
   Cabecera multilínea
   con -- falso comentario de línea dentro
   y 'comillas' sin cerrar: ' "
*/
-- Comentario de línea al inicio
CREATE TABLE   "my  table" (      -- identificador con doble espacio
    id      INTEGER PRIMARY KEY,
    `name`  TEXT    NOT NULL,     /* backticks */
    note    TEXT,
    n       INTEGER
);

INSERT INTO "my  table" (`name`, note, n) VALUES
    ('plain',        'a    b    c',            1),   -- espacios dentro del literal
    ('dash',         'x -- not a comment',     2),   -- -- dentro de comillas
    ('block',        'x /* not a comment */ y', 3),  /* bloque dentro de comillas */
    ('escaped',      'it''s ''quoted''',       4),   -- comilla duplicada
    ('dq-inside',    'say "hi" ok',            5),   -- comilla doble dentro de simple
    ('sq-inside',    "say 'hi' ok",            6),   -- comilla simple dentro de doble
    ('semicolon',    'a; b; c;',               7),
    ('newline',      'line1
line2    with   spaces',                      8),   -- salto de línea real dentro del literal
    ('utf8',         'ñandú 日本 🦀 café',       9),
    ('empty',        '',                      10),
    ('only-quotes',  '''''',                  11);

-- Operadores que se parecen a comentarios
SELECT 10 - 3,  10 - -3,  10 / 2,  10 * 2,  10-3 FROM "my  table" LIMIT 1;

-- Comentario pegado a tokens
SELECT/*pegado*/1,/*otro*/2/*y otro*/;

-- Alias con comilla (si pierdes el espacio cambia el significado: 'a' 'b' != 'a''b')
SELECT 'a' 'b';

/* Consulta final */
SELECT   `name`  ,   note   ,   n
FROM     "my  table"
WHERE    note LIKE '%--%'
   OR    note LIKE '%/*%'
   OR    note =  'it''s ''quoted'''   -- fin de línea
ORDER BY n DESC;

-- Identificadores entre corchetes: todo lo de dentro es literal
SELECT   [my  col],   [a -- b],   [it's],   [/* x */]
FROM     (SELECT 1 AS "my  col", 2 AS "a -- b", 3 AS "it's", 4 AS "/* x */");

-- Variables con paréntesis: lo de dentro forma parte del nombre de la variable
SELECT   $cfg2(a--b),   $cfg(it's),   @cfg(/*x*/),   :ns::cfg(key),
         $cfg(a--b)IN(/**/);   -- el segundo paréntesis ya es SQL normal   /* sin salto de línea al final */ -- comentario final sin \n
