# sqllings

SQL exercises for developers who prefer the terminal. Inspired by `rustlings`.

## The Philosophy

Existing SQL trainers are often overengineered, corporate, or hidden behind heavy web interfaces that get in the way. **sqllings** is a lightweight CLI tool designed for a quick refresh before an interview or a new project. 

- **No Web UI**: Stay in your editor and terminal.
- **SQLite Driven**: Exercises run against a real, in-memory SQLite instance. 
- **Standard Focused**: Because we use SQLite, engine-specific features like PostgreSQL's `JSONB` are omitted in favor of standard relational logic.
- **Focused**: Quizzes and tasks are intentionally kept small to respect your time.

If you want a more narrative, gamified experience, check out [SQL Noir](https://www.sqlnoir.com/).

## Usage

Run the wrapper script to see your current progress:
```bash
./sqllings
```

### Commands
- `./sqllings list`: Show all tasks and their current status.
- `./sqllings verify [name]`: Run your solution against the validator.
- `./sqllings exec [name]`: Run your SQL and see the raw output (for debugging).
- `./sqllings hint [name]`: Get a small nudge in the right direction.
- `./sqllings reset <name>`: Clear progress for a specific exercise.

## Workflow

1. Look for the next pending task in the `exercises/` directory.
2. Open the `.sql` file, read the table schema and task description.
3. Write your query.
4. Run `./sqllings verify` to check your work.

The tool validates either the returned rows (for `SELECT`) or the resulting database state (for `INSERT`/`UPDATE`/`DELETE`).

## Curriculum

1. **Selection**: Basics, Aliases, Arithmetic.
2. **Filtering**: `WHERE`, `LIKE`, `BETWEEN`, `ORDER BY`, `LIMIT`.
3. **Functions & Nulls**: String/Date ops, `COALESCE`.
4. **DML**: `INSERT`, `UPDATE`, `DELETE`, `TRIM`.
5. **Aggregation**: `COUNT`, `SUM`, `AVG`, `GROUP BY`, `HAVING`.
6. **Joins**: Inner, Left, Self, Cross, and SQLite-style Full Joins.
7. **Logic**: Subqueries, `EXISTS`, `CASE`.
8. **Schema**: `CREATE`, Constraints, Foreign Keys, Indexing.
9. **Migrations**: `ALTER`, Normalization, Denormalization.
10. **Advanced**: CTEs, Views, Triggers.
11. **Window Functions**: `ROW_NUMBER`, `RANK`, `PARTITION BY`, `LEAD`/`LAG`.
