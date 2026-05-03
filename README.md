# sqllings

SQL exercises for developers who prefer the terminal. Inspired by [rustlings](https://rustlings.rust-lang.org/).

## The Philosophy
I wanted a light and simple tool to solve a bunch of SQL tasks for interview prep. 
However, it quickly turned out that most existing learning tools are either corporate crap, skip over important bits, or are just unpleasant to use. And so, `sqllings` were born:
* Simple CLI interface: works fast, doesn't nag you for a credit card or something
* Covers more or less everything which can be covered with SQLite
* Tasks are small and focused, you can rehearse a topic without spending 20 minutes of your time figuring out unrelated stuff

## Usage
Run the wrapper script to see your current progress:
```bash
./sqllings
```

### Commands
- `./sqllings list`: Show all tasks and their current status.
- `./sqllings verify [name]`: Run your solution against the validator.
- `./sqllings exec [name]`: Run your SQL and see the raw output (for debugging).
- `./sqllings hint [name]`: Get a nudge in the right direction.
- `./sqllings watch [name]`: Watch an exercise file and re-verify on every save.
- `./sqllings reset <name>`: Clear progress for a specific exercise.

## Workflow

1. Look for the next pending task in the `exercises/` directory.
2. Open the `.sql` file, read the table schema and task description.
3. Write your query.
4. Run `./sqllings verify` to check your work.

**Tip:** Use `./sqllings watch` to automatically re-verify whenever you save the file — no need to keep running `verify` manually. It auto-advances to the next exercise on success.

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

## What's next?
* If you want to solve more SQL quizzes, go to [Leetcode](https://leetcode.com/studyplan/top-sql-50/).
* If you want a more interactive, gamified approach, look at [SQL Noir](https://www.sqlnoir.com/).
* If you are doing interview prep, read more about distributed databases and Postgres-specific features:
    * [Article on Write-Ahead-Logs](https://blog.dataengineerthings.org/postgresql-wal-internals-for-data-engineers-ef6229584a99)
    * [Basic overview of Arrays](https://www.tigerdata.com/learn/understanding-postgresql-array-functions)
    * [Basic overview of JSONB](https://neon.com/postgresql/postgresql-json-functions/postgresql-jsonb-operators)