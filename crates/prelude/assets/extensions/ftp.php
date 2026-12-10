<?php

namespace {
    /**
     * @var int
     */
    const FTP_ASCII = UNKNOWN;

    /**
     * @var int
     */
    const FTP_TEXT = UNKNOWN;

    /**
     * @var int
     */
    const FTP_BINARY = UNKNOWN;

    /**
     * @var int
     */
    const FTP_IMAGE = UNKNOWN;

    /**
     * @var int
     */
    const FTP_AUTORESUME = UNKNOWN;

    /**
     * @var int
     */
    const FTP_TIMEOUT_SEC = UNKNOWN;

    /**
     * @var int
     */
    const FTP_AUTOSEEK = UNKNOWN;

    /**
     * @var int
     */
    const FTP_USEPASVADDRESS = UNKNOWN;

    /**
     * @var int
     */
    const FTP_FAILED = UNKNOWN;

    /**
     * @var int
     */
    const FTP_FINISHED = UNKNOWN;

    /**
     * @var int
     */
    const FTP_MOREDATA = UNKNOWN;

    /**
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_connect(string $hostname, int $port = 21, int $timeout = 90) {}

    #[Mago\AvailableSince(80100)]
    function ftp_connect(string $hostname, int $port = 21, int $timeout = 90): FTP\Connection|false {}

    /**
     * @return false|resource
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_ssl_connect(string $hostname, int $port = 21, int $timeout = 90) {}

    #[Mago\AvailableSince(80100)]
    function ftp_ssl_connect(string $hostname, int $port = 21, int $timeout = 90): FTP\Connection|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_login($ftp, string $username, #[\SensitiveParameter] string $password): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_login(FTP\Connection $ftp, string $username, #[\SensitiveParameter] string $password): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_pwd($ftp): string|false {}

    #[Mago\AvailableSince(80100)]
    function ftp_pwd(FTP\Connection $ftp): string|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_cdup($ftp): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_cdup(FTP\Connection $ftp): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_chdir($ftp, string $directory): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_chdir(FTP\Connection $ftp, string $directory): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_exec($ftp, string $command): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_exec(FTP\Connection $ftp, string $command): bool {}

    /**
     * @return array<int, string>|null
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_raw($ftp, string $command): ?array {}

    /**
     * @return array<int, string>|null
     */
    #[Mago\AvailableSince(80100)]
    function ftp_raw(FTP\Connection $ftp, string $command): ?array {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_mkdir($ftp, string $directory): string|false {}

    #[Mago\AvailableSince(80100)]
    function ftp_mkdir(FTP\Connection $ftp, string $directory): string|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_rmdir($ftp, string $directory): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_rmdir(FTP\Connection $ftp, string $directory): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_chmod($ftp, int $permissions, string $filename): int|false {}

    #[Mago\AvailableSince(80100)]
    function ftp_chmod(FTP\Connection $ftp, int $permissions, string $filename): int|false {}

    /** @param string $response */
    #[Mago\AvailableUntil(80099)]
    function ftp_alloc($ftp, int $size, &$response = null): bool {}

    /** @param string $response */
    #[Mago\AvailableSince(80100)]
    function ftp_alloc(FTP\Connection $ftp, int $size, &$response = null): bool {}

    /**
     * @return array<int, string>|false
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_nlist($ftp, string $directory): array|false {}

    /**
     * @return array<int, string>|false
     */
    #[Mago\AvailableSince(80100)]
    function ftp_nlist(FTP\Connection $ftp, string $directory): array|false {}

    /**
     * @return array<int, string>|false
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_rawlist($ftp, string $directory, bool $recursive = false): array|false {}

    /**
     * @return array<int, string>|false
     */
    #[Mago\AvailableSince(80100)]
    function ftp_rawlist(FTP\Connection $ftp, string $directory, bool $recursive = false): array|false {}

    /**
     * @return array<int, array>|false
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_mlsd($ftp, string $directory): array|false {}

    /**
     * @return array<int, array>|false
     */
    #[Mago\AvailableSince(80100)]
    function ftp_mlsd(FTP\Connection $ftp, string $directory): array|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_systype($ftp): string|false {}

    #[Mago\AvailableSince(80100)]
    function ftp_systype(FTP\Connection $ftp): string|false {}

    /** @param resource $stream */
    #[Mago\AvailableUntil(80099)]
    function ftp_fget(
        $ftp,
        $stream,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /** @param resource $stream */
    #[Mago\AvailableSince(80100)]
    function ftp_fget(
        FTP\Connection $ftp,
        $stream,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /** @param resource $stream */
    #[Mago\AvailableUntil(80099)]
    function ftp_nb_fget(
        $ftp,
        $stream,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int {}

    /** @param resource $stream */
    #[Mago\AvailableSince(80100)]
    function ftp_nb_fget(
        FTP\Connection $ftp,
        $stream,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_pasv($ftp, bool $enable): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_pasv(FTP\Connection $ftp, bool $enable): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_get(
        $ftp,
        string $local_filename,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_get(
        FTP\Connection $ftp,
        string $local_filename,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_nb_get(
        $ftp,
        string $local_filename,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int {}

    #[Mago\AvailableSince(80100)]
    function ftp_nb_get(
        FTP\Connection $ftp,
        string $local_filename,
        string $remote_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_nb_continue($ftp): int {}

    #[Mago\AvailableSince(80100)]
    function ftp_nb_continue(FTP\Connection $ftp): int {}

    /** @param resource $stream */
    #[Mago\AvailableUntil(80099)]
    function ftp_fput(
        $ftp,
        string $remote_filename,
        $stream,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /** @param resource $stream */
    #[Mago\AvailableSince(80100)]
    function ftp_fput(
        FTP\Connection $ftp,
        string $remote_filename,
        $stream,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /** @param resource $stream */
    #[Mago\AvailableUntil(80099)]
    function ftp_nb_fput(
        $ftp,
        string $remote_filename,
        $stream,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int {}

    /** @param resource $stream */
    #[Mago\AvailableSince(80100)]
    function ftp_nb_fput(
        FTP\Connection $ftp,
        string $remote_filename,
        $stream,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_put(
        $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_put(
        FTP\Connection $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_append(
        $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
    ): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_append(
        FTP\Connection $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
    ): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_nb_put(
        $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int|false {}

    #[Mago\AvailableSince(80100)]
    function ftp_nb_put(
        FTP\Connection $ftp,
        string $remote_filename,
        string $local_filename,
        int $mode = FTP_BINARY,
        int $offset = 0,
    ): int|false {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_size($ftp, string $filename): int {}

    #[Mago\AvailableSince(80100)]
    function ftp_size(FTP\Connection $ftp, string $filename): int {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_mdtm($ftp, string $filename): int {}

    #[Mago\AvailableSince(80100)]
    function ftp_mdtm(FTP\Connection $ftp, string $filename): int {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_rename($ftp, string $from, string $to): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_rename(FTP\Connection $ftp, string $from, string $to): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_delete($ftp, string $filename): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_delete(FTP\Connection $ftp, string $filename): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_site($ftp, string $command): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_site(FTP\Connection $ftp, string $command): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_close($ftp): bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_close(FTP\Connection $ftp): bool {}

    /** @alias ftp_close */
    #[Mago\AvailableUntil(80099)]
    function ftp_quit($ftp): bool {}

    /** @alias ftp_close */
    #[Mago\AvailableSince(80100)]
    function ftp_quit(FTP\Connection $ftp): bool {}

    /** @param int|bool $value */
    #[Mago\AvailableUntil(80099)]
    function ftp_set_option($ftp, int $option, $value): bool {}

    /** @param int|bool $value */
    #[Mago\AvailableSince(80100)]
    function ftp_set_option(FTP\Connection $ftp, int $option, $value): bool {}

    /**
     * @param resource $ftp
     */
    #[Mago\AvailableUntil(80099)]
    function ftp_get_option($ftp, int $option): int|bool {}

    #[Mago\AvailableSince(80100)]
    function ftp_get_option(FTP\Connection $ftp, int $option): int|bool {}
}

namespace FTP {
    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Connection
    {
        private function __construct() {}
    }
}
