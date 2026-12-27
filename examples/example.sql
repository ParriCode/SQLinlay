/* Creating users table*/
CREATE TABLE users{
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL, --name must be provider
    email TEXT UNIQUE NOT NULL, --emails must be unique, we need to indenitfy users by his email
    age INTEGER CHECK (age >= 0  )
}

/* print all users table*/
SELECT * FROM users;
