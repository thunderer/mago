<?php

/**
 * @var int
 */
const SQLITE3_ASSOC = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_NUM = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_BOTH = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_INTEGER = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_FLOAT = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_TEXT = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_BLOB = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_NULL = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_OPEN_READONLY = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_OPEN_READWRITE = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_OPEN_CREATE = UNKNOWN;

/**
 * @var int
 */
const SQLITE3_DETERMINISTIC = UNKNOWN;

#[Mago\AvailableSince(80300)]
class SQLite3Exception extends \Exception {}

#[Mago\NotCloneable]
class SQLite3
{
    #[Mago\AvailableUntil(80399)]
    public const OK = 0;

    #[Mago\AvailableSince(80400)]
    public const int OK = 0;

    #[Mago\AvailableUntil(80399)]
    public const DENY = 1;

    #[Mago\AvailableSince(80400)]
    public const int DENY = 1;

    #[Mago\AvailableUntil(80399)]
    public const IGNORE = 2;

    #[Mago\AvailableSince(80400)]
    public const int IGNORE = 2;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_INDEX = 1;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_INDEX = 1;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TABLE = 2;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TABLE = 2;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TEMP_INDEX = 3;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TEMP_INDEX = 3;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TEMP_TABLE = 4;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TEMP_TABLE = 4;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TEMP_TRIGGER = 5;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TEMP_TRIGGER = 5;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TEMP_VIEW = 6;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TEMP_VIEW = 6;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_TRIGGER = 7;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_TRIGGER = 7;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_VIEW = 8;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_VIEW = 8;

    #[Mago\AvailableUntil(80399)]
    public const DELETE = 9;

    #[Mago\AvailableSince(80400)]
    public const int DELETE = 9;

    #[Mago\AvailableUntil(80399)]
    public const DROP_INDEX = 10;

    #[Mago\AvailableSince(80400)]
    public const int DROP_INDEX = 10;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TABLE = 11;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TABLE = 11;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TEMP_INDEX = 12;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TEMP_INDEX = 12;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TEMP_TABLE = 13;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TEMP_TABLE = 13;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TEMP_TRIGGER = 14;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TEMP_TRIGGER = 14;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TEMP_VIEW = 15;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TEMP_VIEW = 15;

    #[Mago\AvailableUntil(80399)]
    public const DROP_TRIGGER = 16;

    #[Mago\AvailableSince(80400)]
    public const int DROP_TRIGGER = 16;

    #[Mago\AvailableUntil(80399)]
    public const DROP_VIEW = 17;

    #[Mago\AvailableSince(80400)]
    public const int DROP_VIEW = 17;

    #[Mago\AvailableUntil(80399)]
    public const INSERT = 18;

    #[Mago\AvailableSince(80400)]
    public const int INSERT = 18;

    #[Mago\AvailableUntil(80399)]
    public const PRAGMA = 19;

    #[Mago\AvailableSince(80400)]
    public const int PRAGMA = 19;

    #[Mago\AvailableUntil(80399)]
    public const READ = 20;

    #[Mago\AvailableSince(80400)]
    public const int READ = 20;

    #[Mago\AvailableUntil(80399)]
    public const SELECT = 21;

    #[Mago\AvailableSince(80400)]
    public const int SELECT = 21;

    #[Mago\AvailableUntil(80399)]
    public const TRANSACTION = 22;

    #[Mago\AvailableSince(80400)]
    public const int TRANSACTION = 22;

    #[Mago\AvailableUntil(80399)]
    public const UPDATE = 23;

    #[Mago\AvailableSince(80400)]
    public const int UPDATE = 23;

    #[Mago\AvailableUntil(80399)]
    public const ATTACH = 24;

    #[Mago\AvailableSince(80400)]
    public const int ATTACH = 24;

    #[Mago\AvailableUntil(80399)]
    public const DETACH = 25;

    #[Mago\AvailableSince(80400)]
    public const int DETACH = 25;

    #[Mago\AvailableUntil(80399)]
    public const ALTER_TABLE = 26;

    #[Mago\AvailableSince(80400)]
    public const int ALTER_TABLE = 26;

    #[Mago\AvailableUntil(80399)]
    public const REINDEX = 27;

    #[Mago\AvailableSince(80400)]
    public const int REINDEX = 27;

    #[Mago\AvailableUntil(80399)]
    public const ANALYZE = 28;

    #[Mago\AvailableSince(80400)]
    public const int ANALYZE = 28;

    #[Mago\AvailableUntil(80399)]
    public const CREATE_VTABLE = 29;

    #[Mago\AvailableSince(80400)]
    public const int CREATE_VTABLE = 29;

    #[Mago\AvailableUntil(80399)]
    public const DROP_VTABLE = 30;

    #[Mago\AvailableSince(80400)]
    public const int DROP_VTABLE = 30;

    #[Mago\AvailableUntil(80399)]
    public const FUNCTION = 31;

    #[Mago\AvailableSince(80400)]
    public const int FUNCTION = 31;

    #[Mago\AvailableUntil(80399)]
    public const SAVEPOINT = 32;

    #[Mago\AvailableSince(80400)]
    public const int SAVEPOINT = 32;

    #[Mago\AvailableUntil(80399)]
    public const COPY = 0;

    #[Mago\AvailableSince(80400)]
    public const int COPY = 0;

    #[Mago\AvailableUntil(80399)]
    public const RECURSIVE = 33;

    #[Mago\AvailableSince(80400)]
    public const int RECURSIVE = 33;

    public function __construct(
        string $filename,
        int $flags = SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE,
        string $encryptionKey = '',
    ) {}

    /** @tentative-return-type */
    public function open(
        string $filename,
        int $flags = SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE,
        string $encryptionKey = '',
    ): void {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function close() {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function close(): bool {}

    /**
     * @return array{versionString: string, versionNumber: int}
     * @tentative-return-type
     */
    public static function version(): array {}

    /** @tentative-return-type */
    public function lastInsertRowID(): int {}

    /** @tentative-return-type */
    public function lastErrorCode(): int {}

    /** @tentative-return-type */
    public function lastExtendedErrorCode(): int {}

    /** @tentative-return-type */
    public function lastErrorMsg(): string {}

    /** @tentative-return-type */
    public function changes(): int {}

    /** @tentative-return-type */
    public function busyTimeout(int $milliseconds): bool {}

    /** @tentative-return-type */
    public function loadExtension(string $name): bool {}

    /** @tentative-return-type */
    public function backup(
        SQLite3 $destination,
        string $sourceDatabase = 'main',
        string $destinationDatabase = 'main',
    ): bool {}

    /** @tentative-return-type */
    public static function escapeString(string $string): string {}

    /** @tentative-return-type */
    public function prepare(string $query): SQLite3Stmt|false {}

    /** @tentative-return-type */
    public function exec(string $query): bool {}

    /** @tentative-return-type */
    public function query(string $query): SQLite3Result|false {}

    /** @tentative-return-type */
    public function querySingle(string $query, bool $entireRow = false): mixed {}

    /** @tentative-return-type */
    public function createFunction(string $name, callable $callback, int $argCount = -1, int $flags = 0): bool {}

    /** @tentative-return-type */
    public function createAggregate(
        string $name,
        callable $stepCallback,
        callable $finalCallback,
        int $argCount = -1,
    ): bool {}

    /** @tentative-return-type */
    public function createCollation(string $name, callable $callback): bool {}

    /** @return resource|false */
    public function openBlob(
        string $table,
        string $column,
        int $rowid,
        string $database = 'main',
        int $flags = SQLITE3_OPEN_READONLY,
    ) {}

    /** @tentative-return-type */
    public function enableExceptions(bool $enable = false): bool {}

    /** @tentative-return-type */
    public function enableExtendedResultCodes(bool $enable = true): bool {}

    /** @tentative-return-type */
    public function setAuthorizer(?callable $callback): bool {}
}

#[Mago\NotCloneable]
class SQLite3Stmt
{
    private function __construct(SQLite3 $sqlite3, string $query) {}

    /** @tentative-return-type */
    public function bindParam(string|int $param, mixed &$var, int $type = SQLITE3_TEXT): bool {}

    /** @tentative-return-type */
    public function bindValue(string|int $param, mixed $value, int $type = SQLITE3_TEXT): bool {}

    /** @tentative-return-type */
    public function clear(): bool {}

    /**
     * @tentative-return-type
     * @return true
     */
    #[Mago\AvailableUntil(80399)]
    public function close(): bool {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function close(): true {}

    /** @tentative-return-type */
    public function execute(): SQLite3Result|false {}

    /** @tentative-return-type */
    public function getSQL(bool $expand = false): string|false {}

    /** @tentative-return-type */
    public function paramCount(): int {}

    /** @tentative-return-type */
    public function readOnly(): bool {}

    /** @tentative-return-type */
    public function reset(): bool {}

    #[Mago\AvailableSince(80500)]
    public function busy(): bool {}

    #[Mago\AvailableSince(80500)]
    public const int EXPLAIN_MODE_PREPARED = 0;

    #[Mago\AvailableSince(80500)]
    public const int EXPLAIN_MODE_EXPLAIN = 1;

    #[Mago\AvailableSince(80500)]
    public const int EXPLAIN_MODE_EXPLAIN_QUERY_PLAN = 2;

    #[Mago\AvailableSince(80500)]
    public function explain(): int {}

    #[Mago\AvailableSince(80500)]
    public function setExplain(int $mode): bool {}
}

#[Mago\NotCloneable]
class SQLite3Result
{
    private function __construct() {}

    /** @tentative-return-type */
    public function numColumns(): int {}

    /** @tentative-return-type */
    public function columnName(int $column): string|false {}

    /** @tentative-return-type */
    public function columnType(int $column): int|false {}

    /** @tentative-return-type */
    public function fetchArray(int $mode = SQLITE3_BOTH): array|false {}

    #[Mago\AvailableSince(80500)]
    public function fetchAll(int $mode = SQLITE3_BOTH): array|false {}

    /** @tentative-return-type */
    public function reset(): bool {}

    /** @return true */
    #[Mago\AvailableUntil(80399)]
    public function finalize() {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function finalize(): true {}
}
