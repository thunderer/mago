<?php

namespace {
    /**
     * @var non-empty-string
     */
    const PGSQL_LIBPQ_VERSION = UNKNOWN;

    /**
     * @var non-empty-string
     */
    #[Deprecated(since: '8.0', message: 'as it is the same as PGSQL_LIBPQ_VERSION')]
    const PGSQL_LIBPQ_VERSION_STR = UNKNOWN;

    /* For connection option */

    /**
     * @var int
     */
    const PGSQL_CONNECT_FORCE_NEW = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECT_ASYNC = UNKNOWN;

    /* For pg_fetch_array() */

    /**
     * @var int
     */
    const PGSQL_ASSOC = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_NUM = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_BOTH = UNKNOWN;

    /* For pg_last_notice() */

    /**
     * @var int
     */
    const PGSQL_NOTICE_LAST = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_NOTICE_ALL = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_NOTICE_CLEAR = UNKNOWN;

    /* For pg_connection_status() */

    /**
     * @var int
     */
    const PGSQL_CONNECTION_BAD = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_OK = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_STARTED = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_MADE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_AWAITING_RESPONSE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_AUTH_OK = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80600)]
    const PGSQL_CONNECTION_SSL_STARTUP = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONNECTION_SETENV = UNKNOWN;

    /* For pg_connect_poll() */
    /**
     * @var int
     */
    const PGSQL_POLLING_FAILED = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_POLLING_READING = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_POLLING_WRITING = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_POLLING_OK = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_POLLING_ACTIVE = UNKNOWN;

    /* For pg_transaction_status() */

    /**
     * @var int
     */
    const PGSQL_TRANSACTION_IDLE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_TRANSACTION_ACTIVE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_TRANSACTION_INTRANS = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_TRANSACTION_INERROR = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_TRANSACTION_UNKNOWN = UNKNOWN;

    /* For pg_set_error_verbosity() */

    /**
     * @var int
     */
    const PGSQL_ERRORS_TERSE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_ERRORS_DEFAULT = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_ERRORS_VERBOSE = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80300)]
    const PGSQL_ERRORS_SQLSTATE = UNKNOWN;

    /* For lo_seek() */

    /**
     * @var int
     */
    const PGSQL_SEEK_SET = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_SEEK_CUR = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_SEEK_END = UNKNOWN;

    /* For pg_result_status() return value type */

    /**
     * @var int
     */
    const PGSQL_STATUS_LONG = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_STATUS_STRING = UNKNOWN;

    /* For pg_result_status() return value */

    /**
     * @var int
     */
    const PGSQL_EMPTY_QUERY = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_COMMAND_OK = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_TUPLES_OK = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80400)]
    const PGSQL_TUPLES_CHUNK = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_COPY_OUT = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_COPY_IN = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_BAD_RESPONSE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_NONFATAL_ERROR = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_FATAL_ERROR = UNKNOWN;

    /* For pg_result_error_field() field codes */

    /**
     * @var int
     */
    const PGSQL_DIAG_SEVERITY = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_SQLSTATE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_MESSAGE_PRIMARY = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_MESSAGE_DETAIL = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_MESSAGE_HINT = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_STATEMENT_POSITION = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_INTERNAL_POSITION = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_INTERNAL_QUERY = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_CONTEXT = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_SOURCE_FILE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_SOURCE_LINE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_SOURCE_FUNCTION = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_SCHEMA_NAME = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_TABLE_NAME = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_COLUMN_NAME = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_DATATYPE_NAME = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DIAG_CONSTRAINT_NAME = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80000)]
    const PGSQL_DIAG_SEVERITY_NONLOCALIZED = UNKNOWN;

    /* pg_convert options */

    /**
     * @var int
     */
    const PGSQL_CONV_IGNORE_DEFAULT = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONV_FORCE_NULL = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_CONV_IGNORE_NOT_NULL = UNKNOWN;

    /* pg_insert/update/delete/select options */

    /**
     * @var int
     */
    const PGSQL_DML_ESCAPE = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DML_NO_CONV = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DML_EXEC = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DML_ASYNC = UNKNOWN;

    /**
     * @var int
     */
    const PGSQL_DML_STRING = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80400)]
    const PGSQL_TRACE_SUPPRESS_TIMESTAMPS = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80300)]
    const PGSQL_TRACE_REGRESS_MODE = UNKNOWN;

    /* For pg_set_error_context_visibility() */

    /**
     * @var int
     */
    #[Mago\AvailableSince(80300)]
    const PGSQL_SHOW_CONTEXT_NEVER = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80300)]
    const PGSQL_SHOW_CONTEXT_ERRORS = UNKNOWN;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80300)]
    const PGSQL_SHOW_CONTEXT_ALWAYS = UNKNOWN;

    /**
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_connect(string $connection_string, int $flags = 0) {}

    #[Mago\AvailableSince(80100)]
    function pg_connect(string $connection_string, int $flags = 0): PgSql\Connection|false {}

    /**
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_pconnect(string $connection_string, int $flags = 0) {}

    #[Mago\AvailableSince(80100)]
    function pg_pconnect(string $connection_string, int $flags = 0): PgSql\Connection|false {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_connect_poll($connection): int {}

    #[Mago\AvailableSince(80100)]
    function pg_connect_poll(PgSql\Connection $connection): int {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_close($connection = null): bool {}

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80299)]
    function pg_close(?PgSql\Connection $connection = null): bool {}

    #[Mago\AvailableSince(80300)]
    function pg_close(?PgSql\Connection $connection = null): true {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_dbname($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_dbname(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_last_error($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_last_error(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_last_error() instead')]
    function pg_errormessage($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_last_error() instead')]
    function pg_errormessage(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_options($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_options(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_port($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_port(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_tty($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_tty(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_host($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_host(?PgSql\Connection $connection = null): string {}

    /**
     * @return array<string, int|string|null>
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_version($connection = null): array {}

    /**
     * @return array<string, int|string|null>
     */
    #[Mago\AvailableSince(80100)]
    function pg_version(?PgSql\Connection $connection = null): array {}

    /**
     * @return array<string, string|null>
     */
    #[Mago\AvailableSince(80400)]
    function pg_jit(?PgSql\Connection $connection = null): array {}

    /**
     * @param PgSql\Connection|string $connection
     */
    function pg_parameter_status($connection, string $name = UNKNOWN): string|false {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_ping($connection = null): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_ping(?PgSql\Connection $connection = null): bool {}

    /**
     * @param PgSql\Connection|string $connection
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_query($connection, string $query = UNKNOWN) {}

    /**
     * @param PgSql\Connection|string $connection
     */
    #[Mago\AvailableSince(80100)]
    function pg_query($connection, string $query = UNKNOWN): PgSql\Result|false {}

    /**
     * @param PgSql\Connection|string $connection
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_exec($connection, string $query = UNKNOWN) {}

    /**
     * @param PgSql\Connection|string $connection
     */
    #[Mago\AvailableSince(80100)]
    function pg_exec($connection, string $query = UNKNOWN): PgSql\Result|false {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|array $query
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_query_params($connection, $query, array $params = UNKNOWN) {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|array $query
     */
    #[Mago\AvailableSince(80100)]
    function pg_query_params($connection, $query, array $params = UNKNOWN): PgSql\Result|false {}

    /**
     * @param PgSql\Connection|string $connection
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_prepare($connection, string $statement_name, string $query = UNKNOWN) {}

    /**
     * @param PgSql\Connection|string $connection
     */
    #[Mago\AvailableSince(80100)]
    function pg_prepare($connection, string $statement_name, string $query = UNKNOWN): PgSql\Result|false {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|array $statement_name
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_execute($connection, $statement_name, array $params = UNKNOWN) {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|array $statement_name
     */
    #[Mago\AvailableSince(80100)]
    function pg_execute($connection, $statement_name, array $params = UNKNOWN): PgSql\Result|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_num_rows($result): int {}

    #[Mago\AvailableSince(80100)]
    function pg_num_rows(PgSql\Result $result): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_num_rows() instead')]
    function pg_numrows($result): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_num_rows() instead')]
    function pg_numrows(PgSql\Result $result): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_num_fields($result): int {}

    #[Mago\AvailableSince(80100)]
    function pg_num_fields(PgSql\Result $result): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_num_fields() instead')]
    function pg_numfields($result): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_num_fields() instead')]
    function pg_numfields(PgSql\Result $result): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_affected_rows($result): int {}

    #[Mago\AvailableSince(80100)]
    function pg_affected_rows(PgSql\Result $result): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_affected_rows() instead')]
    function pg_cmdtuples($result): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_affected_rows() instead')]
    function pg_cmdtuples(PgSql\Result $result): int {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_last_notice($connection, int $mode = PGSQL_NOTICE_LAST): array|string|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_last_notice(PgSql\Connection $connection, int $mode = PGSQL_NOTICE_LAST): array|string|bool {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_table($result, int $field, bool $oid_only = false): string|int|false {}

    #[Mago\AvailableSince(80100)]
    function pg_field_table(PgSql\Result $result, int $field, bool $oid_only = false): string|int|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_name($result, int $field): string {}

    #[Mago\AvailableSince(80100)]
    function pg_field_name(PgSql\Result $result, int $field): string {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_name() instead')]
    function pg_fieldname($result, int $field): string {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_name() instead')]
    function pg_fieldname(PgSql\Result $result, int $field): string {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_size($result, int $field): int {}

    #[Mago\AvailableSince(80100)]
    function pg_field_size(PgSql\Result $result, int $field): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_size() instead')]
    function pg_fieldsize($result, int $field): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_size() instead')]
    function pg_fieldsize(PgSql\Result $result, int $field): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_type($result, int $field): string {}

    #[Mago\AvailableSince(80100)]
    function pg_field_type(PgSql\Result $result, int $field): string {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_type() instead')]
    function pg_fieldtype($result, int $field): string {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_type() instead')]
    function pg_fieldtype(PgSql\Result $result, int $field): string {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_type_oid($result, int $field): string|int {}

    #[Mago\AvailableSince(80100)]
    function pg_field_type_oid(PgSql\Result $result, int $field): string|int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_field_num($result, string $field): int {}

    #[Mago\AvailableSince(80100)]
    function pg_field_num(PgSql\Result $result, string $field): int {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_num() instead')]
    function pg_fieldnum($result, string $field): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_num() instead')]
    function pg_fieldnum(PgSql\Result $result, string $field): int {}

    /**
     * @param string|int|null $row
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_result($result, $row, string|int $field = UNKNOWN): string|false|null {}

    /**
     * @param string|int|null $row
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_result(PgSql\Result $result, $row, string|int $field = UNKNOWN): string|false|null {}

    /**
     * @param string|int $row
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_fetch_result() instead')]
    function pg_result($result, $row, string|int $field = UNKNOWN): string|false|null {}

    /**
     * @param string|int $row
     */
    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_fetch_result() instead')]
    function pg_result(PgSql\Result $result, $row, string|int $field = UNKNOWN): string|false|null {}

    /**
     * @return array<int|string, string|null>|false
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_row($result, ?int $row = null, int $mode = PGSQL_NUM): array|false {}

    /**
     * @return array<int|string, string|null>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_row(PgSql\Result $result, ?int $row = null, int $mode = PGSQL_NUM): array|false {}

    /**
     * @return array<int|string, string|null>|false
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_assoc($result, ?int $row = null): array|false {}

    /**
     * @return array<int|string, string|null>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_assoc(PgSql\Result $result, ?int $row = null): array|false {}

    /**
     * @return array<int|string, string|null>|false
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_array($result, ?int $row = null, int $mode = PGSQL_BOTH): array|false {}

    /**
     * @return array<int|string, string|null>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_array(PgSql\Result $result, ?int $row = null, int $mode = PGSQL_BOTH): array|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_object(
        $result,
        ?int $row = null,
        string $class = 'stdClass',
        array $constructor_args = [],
    ): object|false {}

    #[Mago\AvailableSince(80100)]
    function pg_fetch_object(
        PgSql\Result $result,
        ?int $row = null,
        string $class = 'stdClass',
        array $constructor_args = [],
    ): object|false {}

    /**
     * @return list<array<int|string, string|null>>
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_all($result, int $mode = PGSQL_ASSOC): array {}

    /**
     * @return list<array<int|string, string|null>>
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_all(PgSql\Result $result, int $mode = PGSQL_ASSOC): array {}

    /**
     * @return list<string|null>
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_fetch_all_columns($result, int $field = 0): array {}

    /**
     * @return list<string|null>
     */
    #[Mago\AvailableSince(80100)]
    function pg_fetch_all_columns(PgSql\Result $result, int $field = 0): array {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_result_seek($result, int $row): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_result_seek(PgSql\Result $result, int $row): bool {}

    /** @param string|int|null $row */
    #[Mago\AvailableUntil(80099)]
    function pg_field_prtlen($result, $row, string|int $field = UNKNOWN): int|false {}

    /** @param string|int|null $row */
    #[Mago\AvailableSince(80100)]
    function pg_field_prtlen(PgSql\Result $result, $row, string|int $field = UNKNOWN): int|false {}

    /**
     * @param string|int $row
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_prtlen() instead')]
    function pg_fieldprtlen($result, $row, string|int $field = UNKNOWN): int|false {}

    /**
     * @param string|int $row
     */
    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_prtlen() instead')]
    function pg_fieldprtlen(PgSql\Result $result, $row, string|int $field = UNKNOWN): int|false {}

    /** @param string|int|null $row */
    #[Mago\AvailableUntil(80099)]
    function pg_field_is_null($result, $row, string|int $field = UNKNOWN): int|false {}

    /** @param string|int|null $row */
    #[Mago\AvailableSince(80100)]
    function pg_field_is_null(PgSql\Result $result, $row, string|int $field = UNKNOWN): int|false {}

    /**
     * @param string|int $row
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_field_is_null() instead')]
    function pg_fieldisnull($result, $row, string|int $field = UNKNOWN): int|false {}

    /**
     * @param string|int $row
     */
    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_field_is_null() instead')]
    function pg_fieldisnull(PgSql\Result $result, $row, string|int $field = UNKNOWN): int|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_free_result($result): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_free_result(PgSql\Result $result): bool {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_free_result() instead')]
    function pg_freeresult($result): bool {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_free_result() instead')]
    function pg_freeresult(PgSql\Result $result): bool {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_last_oid($result): string|int|false {}

    #[Mago\AvailableSince(80100)]
    function pg_last_oid(PgSql\Result $result): string|int|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_last_oid() instead')]
    function pg_getlastoid($result): string|int|false {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_last_oid() instead')]
    function pg_getlastoid(PgSql\Result $result): string|int|false {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_trace(
        string $filename,
        string $mode = 'w',
        $connection = null,
    ): bool {}

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80299)]
    function pg_trace(
        string $filename,
        string $mode = 'w',
        ?PgSql\Connection $connection = null,
    ): bool {}

    #[Mago\AvailableSince(80300)]
    function pg_trace(
        string $filename,
        string $mode = 'w',
        ?PgSql\Connection $connection = null,
        int $trace_mode = 0,
    ): bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_untrace($connection = null): bool {}

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80299)]
    function pg_untrace(?PgSql\Connection $connection = null): bool {}

    #[Mago\AvailableSince(80300)]
    function pg_untrace(?PgSql\Connection $connection = null): true {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    function pg_lo_create($connection = UNKNOWN, $oid = UNKNOWN): string|int|false {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    #[Deprecated(since: '8.0', message: 'use pg_lo_create() instead')]
    function pg_locreate($connection = UNKNOWN, $oid = UNKNOWN): string|int|false {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    function pg_lo_unlink($connection, $oid = UNKNOWN): bool {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    #[Deprecated(since: '8.0', message: 'use pg_lo_unlink() instead')]
    function pg_lounlink($connection, $oid = UNKNOWN): bool {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_open($connection, $oid = UNKNOWN, string $mode = UNKNOWN) {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    #[Mago\AvailableSince(80100)]
    function pg_lo_open($connection, $oid = UNKNOWN, string $mode = UNKNOWN): PgSql\Lob|false {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_open() instead')]
    function pg_loopen($connection, $oid = UNKNOWN, string $mode = UNKNOWN) {}

    /**
     * @param PgSql\Connection $connection
     * @param string|int $oid
     */
    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_open() instead')]
    function pg_loopen($connection, $oid = UNKNOWN, string $mode = UNKNOWN): PgSql\Lob|false {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_close($lob): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_close(PgSql\Lob $lob): bool {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_close() instead')]
    function pg_loclose($lob): bool {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_close() instead')]
    function pg_loclose(PgSql\Lob $lob): bool {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_read($lob, int $length = 8192): string|false {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_read(PgSql\Lob $lob, int $length = 8192): string|false {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_read() instead')]
    function pg_loread($lob, int $length = 8192): string|false {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_read() instead')]
    function pg_loread(PgSql\Lob $lob, int $length = 8192): string|false {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_write($lob, string $data, ?int $length = null): int|false {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_write(PgSql\Lob $lob, string $data, ?int $length = null): int|false {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_write() instead')]
    function pg_lowrite($lob, string $data, ?int $length = null): int|false {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_write() instead')]
    function pg_lowrite(PgSql\Lob $lob, string $data, ?int $length = null): int|false {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_read_all($lob): int {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_read_all(PgSql\Lob $lob): int {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_read_all() instead')]
    function pg_loreadall($lob): int {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_lo_read_all() instead')]
    function pg_loreadall(PgSql\Lob $lob): int {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|int $filename
     * @param string|int $oid
     */
    function pg_lo_import($connection, $filename = UNKNOWN, $oid = UNKNOWN): string|int|false {}

    /**
     * @param PgSql\Connection|string $connection
     * @param string|int $filename
     * @param string|int $oid
     */
    #[Deprecated(since: '8.0', message: 'use pg_lo_import() instead')]
    function pg_loimport($connection, $filename = UNKNOWN, $oid = UNKNOWN): string|int|false {}

    /**
     * @param PgSql\Connection|string|int $connection
     * @param string|int $oid
     * @param string|int $filename
     */
    function pg_lo_export($connection, $oid = UNKNOWN, $filename = UNKNOWN): bool {}

    /**
     * @param PgSql\Connection|string|int $connection
     * @param string|int $oid
     * @param string|int $filename
     */
    #[Deprecated(since: '8.0', message: 'use pg_lo_export() instead')]
    function pg_loexport($connection, $oid = UNKNOWN, $filename = UNKNOWN): bool {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_seek($lob, int $offset, int $whence = SEEK_CUR): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_seek(PgSql\Lob $lob, int $offset, int $whence = SEEK_CUR): bool {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_tell($lob): int {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_tell(PgSql\Lob $lob): int {}

    /**
     * @param resource $lob
     */
    #[Mago\AvailableUntil(80099)]
    function pg_lo_truncate($lob, int $size): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_lo_truncate(PgSql\Lob $lob, int $size): bool {}

    /** @param PgSql\Connection|int $connection */
    function pg_set_error_verbosity($connection, int $verbosity = UNKNOWN): int|false {}

    /** @param PgSql\Connection|string $connection */
    function pg_set_client_encoding($connection, string $encoding = UNKNOWN): int {}

    /**
     * @param PgSql\Connection|string $connection
     */
    #[Deprecated(since: '8.0', message: 'use pg_set_client_encoding() instead')]
    function pg_setclientencoding($connection, string $encoding = UNKNOWN): int {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_client_encoding($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    function pg_client_encoding(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    #[Deprecated(since: '8.0', message: 'use pg_client_encoding() instead')]
    function pg_clientencoding($connection = null): string {}

    #[Mago\AvailableSince(80100)]
    #[Deprecated(since: '8.0', message: 'use pg_client_encoding() instead')]
    function pg_clientencoding(?PgSql\Connection $connection = null): string {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_end_copy($connection = null): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_end_copy(?PgSql\Connection $connection = null): bool {}

    /** @param PgSql\Connection|string $connection */
    function pg_put_line($connection, string $query = UNKNOWN): bool {}

    /**
     * @return array<int, string>|false
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_copy_to(
        $connection,
        string $table_name,
        string $separator = "\t",
        string $null_as = "\\\\N",
    ): array|false {}

    /**
     * @return array<int, string>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_copy_to(
        PgSql\Connection $connection,
        string $table_name,
        string $separator = "\t",
        string $null_as = "\\\\N",
    ): array|false {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_copy_from(
        $connection,
        string $table_name,
        array $rows,
        string $separator = "\t",
        string $null_as = "\\\\N",
    ): bool {}

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80499)]
    function pg_copy_from(
        PgSql\Connection $connection,
        string $table_name,
        array $rows,
        string $separator = "\t",
        string $null_as = "\\\\N",
    ): bool {}

    #[Mago\AvailableSince(80500)]
    function pg_copy_from(
        PgSql\Connection $connection,
        string $table_name,
        array|Traversable $rows,
        string $separator = "\t",
        string $null_as = "\\\\N",
    ): bool {}

    /**
     * @param PgSql\Connection|string $connection
     */
    function pg_escape_string($connection, string $string = UNKNOWN): string {}

    /**
     * @param PgSql\Connection|string $connection
     */
    function pg_escape_bytea($connection, string $string = UNKNOWN): string {}

    function pg_unescape_bytea(string $string): string {}

    /**
     * @param PgSql\Connection|string $connection
     */
    function pg_escape_literal($connection, string $string = UNKNOWN): string|false {}

    /**
     * @param PgSql\Connection|string $connection
     */
    function pg_escape_identifier($connection, string $string = UNKNOWN): string|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_result_error($result): string|false {}

    #[Mago\AvailableSince(80100)]
    function pg_result_error(PgSql\Result $result): string|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_result_error_field($result, int $field_code): string|false|null {}

    #[Mago\AvailableSince(80100)]
    function pg_result_error_field(PgSql\Result $result, int $field_code): string|false|null {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_connection_status($connection): int {}

    #[Mago\AvailableSince(80100)]
    function pg_connection_status(PgSql\Connection $connection): int {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_transaction_status($connection): int {}

    #[Mago\AvailableSince(80100)]
    function pg_transaction_status(PgSql\Connection $connection): int {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_connection_reset($connection): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_connection_reset(PgSql\Connection $connection): bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_cancel_query($connection): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_cancel_query(PgSql\Connection $connection): bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_connection_busy($connection): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_connection_busy(PgSql\Connection $connection): bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_send_query($connection, string $query): int|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_send_query(PgSql\Connection $connection, string $query): int|bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_send_query_params($connection, string $query, array $params): int|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_send_query_params(PgSql\Connection $connection, string $query, array $params): int|bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_send_prepare($connection, string $statement_name, string $query): int|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_send_prepare(PgSql\Connection $connection, string $statement_name, string $query): int|bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_send_execute($connection, string $statement_name, array $params): int|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_send_execute(PgSql\Connection $connection, string $statement_name, array $params): int|bool {}

    /**
     * @param resource $connection
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function pg_get_result($connection) {}

    #[Mago\AvailableSince(80100)]
    function pg_get_result(PgSql\Connection $connection): PgSql\Result|false {}

    /**
     * @param resource $result
     */
    #[Mago\AvailableUntil(80099)]
    function pg_result_status($result, int $mode = PGSQL_STATUS_LONG): string|int {}

    #[Mago\AvailableSince(80100)]
    function pg_result_status(PgSql\Result $result, int $mode = PGSQL_STATUS_LONG): string|int {}

    /**
     * @return array<int|string, int|string>
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_get_notify($connection, int $mode = PGSQL_ASSOC): array|false {}

    /**
     * @return array<int|string, int|string>
     */
    #[Mago\AvailableSince(80100)]
    function pg_get_notify(PgSql\Connection $connection, int $mode = PGSQL_ASSOC): array|false {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_get_pid($connection): int {}

    #[Mago\AvailableSince(80100)]
    function pg_get_pid(PgSql\Connection $connection): int {}

    /**
     * @return resource|false
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_socket($connection) {}

    /**
     * @return resource|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_socket(PgSql\Connection $connection) {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_consume_input($connection): bool {}

    #[Mago\AvailableSince(80100)]
    function pg_consume_input(PgSql\Connection $connection): bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_flush($connection): int|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_flush(PgSql\Connection $connection): int|bool {}

    /**
     * @return array<string, array>|false
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_meta_data($connection, string $table_name, bool $extended = false): array|false {}

    /**
     * @return array<string, array>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_meta_data(PgSql\Connection $connection, string $table_name, bool $extended = false): array|false {}

    /**
     * @return array<string, mixed>|false
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_convert($connection, string $table_name, array $values, int $flags = 0): array|false {}

    /**
     * @return array<string, mixed>|false
     */
    #[Mago\AvailableSince(80100)]
    function pg_convert(PgSql\Connection $connection, string $table_name, array $values, int $flags = 0): array|false {}

    /**
     * @param resource $connection
     * @return bool|resource|string
     */
    #[Mago\AvailableUntil(80099)]
    function pg_insert(
        $connection,
        string $table_name,
        array $values,
        int $flags = PGSQL_DML_EXEC,
    ) {}

    #[Mago\AvailableSince(80100)]
    function pg_insert(
        PgSql\Connection $connection,
        string $table_name,
        array $values,
        int $flags = PGSQL_DML_EXEC,
    ): PgSql\Result|string|bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_update(
        $connection,
        string $table_name,
        array $values,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
    ): string|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_update(
        PgSql\Connection $connection,
        string $table_name,
        array $values,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
    ): string|bool {}

    /**
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_delete(
        $connection,
        string $table_name,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
    ): string|bool {}

    #[Mago\AvailableSince(80100)]
    function pg_delete(
        PgSql\Connection $connection,
        string $table_name,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
    ): string|bool {}

    /**
     * @return array<int, array>|string|false
     * @param resource $connection
     */
    #[Mago\AvailableUntil(80099)]
    function pg_select(
        $connection,
        string $table_name,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
        int $mode = PGSQL_ASSOC,
    ): array|string|false {}

    /**
     * @return array<int, array>|string|false
     */
    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80399)]
    function pg_select(
        PgSql\Connection $connection,
        string $table_name,
        array $conditions,
        int $flags = PGSQL_DML_EXEC,
        int $mode = PGSQL_ASSOC,
    ): array|string|false {}

    /**
     * @return array<int, array>|string|false
     */
    #[Mago\AvailableSince(80400)]
    function pg_select(
        PgSql\Connection $connection,
        string $table_name,
        array $conditions = [],
        int $flags = PGSQL_DML_EXEC,
        int $mode = PGSQL_ASSOC,
    ): array|string|false {}

    #[Mago\AvailableSince(80300)]
    function pg_set_error_context_visibility(PgSql\Connection $connection, int $visibility): int {}

    #[Mago\AvailableSince(80400)]
    function pg_result_memory_size(PgSql\Result $result): int {}

    #[Mago\AvailableSince(80400)]
    function pg_change_password(
        PgSql\Connection $connection,
        string $user,
        #[SensitiveParameter]
        string $password,
    ): bool {}

    #[Mago\AvailableSince(80400)]
    function pg_put_copy_data(PgSql\Connection $connection, string $cmd): int {}

    #[Mago\AvailableSince(80400)]
    function pg_put_copy_end(PgSql\Connection $connection, ?string $error = null): int {}

    /**
     * @param resource $socket
     */
    #[Mago\AvailableSince(80400)]
    function pg_socket_poll($socket, int $read, int $write, int $timeout = -1): int {}

    #[Mago\AvailableSince(80400)]
    function pg_set_chunked_rows_size(PgSql\Connection $connection, int $size): bool {}

    #[Mago\AvailableSince(80500)]
    function pg_close_stmt(Pgsql\Connection $connection, string $statement_name): PgSql\Result|false {}
}

namespace PgSql {
    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Connection
    {
        private function __construct() {}
    }

    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Result
    {
        private function __construct() {}
    }

    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Lob
    {
        private function __construct() {}
    }
}
