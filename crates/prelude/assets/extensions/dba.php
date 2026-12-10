<?php

namespace Dba {
    #[\Mago\AvailableSince(80400)]
    #[\Mago\NotCloneable]
    final class Connection
    {
        private function __construct() {}
    }
}

namespace {
    /**
     * @var int
     */
    #[Mago\AvailableSince(80200)]
    const DBA_LMDB_USE_SUB_DIR = 0;

    /**
     * @var int
     */
    #[Mago\AvailableSince(80200)]
    const DBA_LMDB_NO_SUB_DIR = UNKNOWN;

    /**
     * @return resource|false
     */
    #[Mago\AvailableUntil(80199)]
    function dba_popen($path, $mode, $handler = null, ...$handler_params) {}

    /**
     * @return resource|false
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_popen(
        string $path,
        string $mode,
        ?string $handler = null,
        int $permission = 0o644,
        int $map_size = 0,
        ?int $flags = null,
    ) {}

    #[Mago\AvailableSince(80400)]
    function dba_popen(
        string $path,
        string $mode,
        ?string $handler = null,
        int $permission = 0o644,
        int $map_size = 0,
        ?int $flags = null,
    ): Dba\Connection|false {}

    /**
     * @return resource|false
     */
    #[Mago\AvailableUntil(80199)]
    function dba_open($path, $mode, $handler = null, ...$handler_params) {}

    /**
     * @return resource|false
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_open(
        string $path,
        string $mode,
        ?string $handler = null,
        int $permission = 0o644,
        int $map_size = 0,
        ?int $flags = null,
    ) {}

    #[Mago\AvailableSince(80400)]
    function dba_open(
        string $path,
        string $mode,
        ?string $handler = null,
        int $permission = 0o644,
        int $map_size = 0,
        ?int $flags = null,
    ): Dba\Connection|false {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80399)]
    function dba_close($dba): void {}

    #[Mago\AvailableSince(80400)]
    function dba_close(Dba\Connection $dba): void {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80199)]
    function dba_exists($key, $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_exists(string|array $key, $dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_exists(string|array $key, Dba\Connection $dba): bool {}

    /**
     * @param int|resource $skip
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80199)]
    function dba_fetch($key, $skip, $dba = null): string|false {}

    /**
     * @param resource|int $dba
     * @param resource|int $skip
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_fetch(string|array $key, $dba, $skip = 0): string|false {}

    /**
     * @param Dba\Connection|int $dba
     * @param Dba\Connection|int $skip
     */
    #[Mago\AvailableSince(80400)]
    function dba_fetch(string|array $key, $dba, $skip = 0): string|false {}

    /**
     * @return array<int, string>|false
     */
    function dba_key_split(string|false|null $key): array|false {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80399)]
    function dba_firstkey($dba): string|false {}

    #[Mago\AvailableSince(80400)]
    function dba_firstkey(Dba\Connection $dba): string|false {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80399)]
    function dba_nextkey($dba): string|false {}

    #[Mago\AvailableSince(80400)]
    function dba_nextkey(Dba\Connection $dba): string|false {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80199)]
    function dba_delete($key, $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_delete(string|array $key, $dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_delete(string|array $key, Dba\Connection $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80199)]
    function dba_insert($key, string $value, $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_insert(string|array $key, string $value, $dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_insert(string|array $key, string $value, Dba\Connection $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80199)]
    function dba_replace($key, string $value, $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    function dba_replace(string|array $key, string $value, $dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_replace(string|array $key, string $value, Dba\Connection $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80399)]
    function dba_optimize($dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_optimize(Dba\Connection $dba): bool {}

    /**
     * @param resource $dba
     */
    #[Mago\AvailableUntil(80399)]
    function dba_sync($dba): bool {}

    #[Mago\AvailableSince(80400)]
    function dba_sync(Dba\Connection $dba): bool {}

    /**
     * @return array<int|string, string>
     */
    function dba_handlers(bool $full_info = false): array {}

    /**
     * @return array<int, string>
     */
    function dba_list(): array {}
}
