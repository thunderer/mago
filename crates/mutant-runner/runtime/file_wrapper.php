<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Closure;
use PHPUnit\Framework\TestCase;
use PHPUnit\Util\PHP\JobRunner;

use function array_diff_key;
use function array_flip;
use function array_intersect_key;
use function array_keys;
use function array_map;
use function chgrp;
use function chmod;
use function chown;
use function class_exists;
use function closedir;
use function count;
use function dirname;
use function fclose;
use function feof;
use function fflush;
use function file_exists;
use function flock;
use function fopen;
use function fread;
use function fseek;
use function fstat;
use function ftell;
use function ftruncate;
use function fwrite;
use function get_included_files;
use function getenv;
use function is_link;
use function lstat;
use function method_exists;
use function mkdir;
use function opendir;
use function putenv;
use function readdir;
use function realpath;
use function rename;
use function restore_error_handler;
use function rewinddir;
use function rmdir;
use function set_error_handler;
use function stat;
use function stream_set_blocking;
use function stream_set_read_buffer;
use function stream_set_timeout;
use function stream_set_write_buffer;
use function stream_wrapper_register;
use function stream_wrapper_restore;
use function stream_wrapper_unregister;
use function touch;
use function unlink;

use const PATH_SEPARATOR;
use const SEEK_SET;
use const STREAM_META_ACCESS;
use const STREAM_META_GROUP;
use const STREAM_META_GROUP_NAME;
use const STREAM_META_OWNER;
use const STREAM_META_OWNER_NAME;
use const STREAM_META_TOUCH;
use const STREAM_MKDIR_RECURSIVE;
use const STREAM_OPTION_BLOCKING;
use const STREAM_OPTION_READ_BUFFER;
use const STREAM_OPTION_READ_TIMEOUT;
use const STREAM_OPTION_WRITE_BUFFER;
use const STREAM_URL_STAT_LINK;
use const STREAM_USE_PATH;

final class FileWrapper
{
    private const CHILD_VARIABLE = 'MAGO_MUTATE_CHILD';

    private const SETTINGS_VARIABLE = 'PHP_INI_SCAN_DIR';

    public const STREAM_OPEN_FOR_INCLUDE = 0x80;

    /** @var array<string, string> */
    private static array $includes = [];

    /** @var array<string, string> */
    private static array $reads = [];

    /** @var array<string, string> */
    private static array $skipped = [];

    /** @var array<string, true> */
    private static array $replaced = [];

    private static bool $active = false;

    private static bool $is_child = false;

    private static bool $narrows = true;

    private static bool $is_narrow = false;

    /** @var resource|null */
    public $context;

    /** @var resource|null */
    private $handle;

    private bool $is_replaced = false;

    /**
     * @param array<string, string> $includes
     * @param array<string, string> $reads
     */
    public static function start(array $includes, array $reads, bool $narrows): void
    {
        self::$includes = $includes;
        self::$reads = $reads;
        self::$narrows = $narrows;
        self::$is_child = getenv(self::CHILD_VARIABLE) !== false;
        self::register();
    }

    public static function skip(string $path): void
    {
        self::$skipped[(string) realpath($path)] = __DIR__ . '/empty.php';
    }

    public static function markChildren(): void
    {
        putenv(self::CHILD_VARIABLE . '=1');
        $_SERVER[self::CHILD_VARIABLE] = '1';

        if (!method_exists(JobRunner::class, 'cliIniOverrides')) {
            $scanned = getenv(self::SETTINGS_VARIABLE);
            $settings = dirname(__DIR__) . '/ini';
            $settings = $scanned === '' ? $settings : $scanned . PATH_SEPARATOR . $settings;

            putenv(self::SETTINGS_VARIABLE . '=' . $settings);
            $_SERVER[self::SETTINGS_VARIABLE] = $settings;
        }
    }

    public static function narrow(): void
    {
        if (self::$is_narrow) {
            return;
        }

        self::$is_narrow = true;
        self::$skipped = [];
        self::restore();

        stream_wrapper_register(Replacement::SCHEME, Replacement::class);

        $mapped = [];
        foreach (Classes::getLoaders() as $loader) {
            $classes = Classes::find($loader, array_keys(self::$includes));
            $loader->addClassMap(array_map(Replacement::getUrl(...), $classes));
            $mapped += array_flip(array_map(realpath(...), $classes));
        }

        if (array_diff_key(self::$includes, self::$replaced, $mapped) !== []) {
            Classes::wrapOtherLoaders();
        }
    }

    public static function replace(string $path): ?string
    {
        $original = isset(self::$includes[$path]) ? $path : (string) realpath($path);
        $replacement = self::$includes[$original] ?? null;
        if ($replacement !== null) {
            Run::$preparation?->pause();
            self::$replaced[$original] = true;
        }

        return $replacement;
    }

    /** @return list<string> */
    public static function missed(): array
    {
        $included = array_intersect_key(self::$includes, array_flip(get_included_files()));

        return array_keys(array_diff_key($included, self::$replaced));
    }

    public static function native(Closure $operation): mixed
    {
        if (!self::$active) {
            return $operation();
        }

        $errors = [];
        $handler = set_error_handler(static function (int $level, string $message, string $file, int $line) use (&$errors): bool {
            $errors[] = [$level, $message, $file, $line];

            return true;
        });

        if ($handler === null) {
            restore_error_handler();
        }

        self::restore();

        try {
            $result = $operation();
        } finally {
            self::register();

            if ($handler !== null) {
                restore_error_handler();
            }
        }

        foreach ($errors as $error) {
            $handler(...$error);
        }

        return $result;
    }

    private static function register(): void
    {
        stream_wrapper_unregister('file');
        stream_wrapper_register('file', self::class);
        self::$active = true;
    }

    private static function restore(): void
    {
        stream_wrapper_restore('file');
        self::$active = false;
    }

    private static function isDone(): bool
    {
        return count(self::$replaced) === count(self::$includes);
    }

    public static function loadClass(callable $loader, string $class): void
    {
        if (self::$active || self::isDone()) {
            $loader($class);

            return;
        }

        self::register();

        try {
            $loader($class);
        } finally {
            self::restore();
        }
    }

    public function stream_open(string $path, string $mode, int $options): bool
    {
        Run::hide();
        if (self::$is_child && self::$narrows && class_exists(TestCase::class, false)) {
            self::narrow();
        }

        $context = $this->context;
        $use_path = ($options & STREAM_USE_PATH) !== 0;
        $is_include = ($options & self::STREAM_OPEN_FOR_INCLUDE) !== 0;
        $replacements = $is_include ? self::$includes : self::$reads;
        $original = isset($replacements[$path]) ? $path : (string) realpath($path);
        $replacement = $replacements[$original] ?? null;
        $target = $replacement ?? ($is_include ? self::$skipped[$original] ?? $path : $path);

        if ($is_include && $replacement !== null) {
            Run::$preparation?->pause();
        }

        $handle = self::native(static fn() => fopen($target, $mode, $use_path, $context));
        if ($handle === false) {
            return false;
        }

        $this->handle = $handle;
        $this->is_replaced = $target !== $path;
        if ($is_include && $replacement !== null) {
            self::$replaced[$original] = true;
        }

        return true;
    }

    public function stream_close(): void
    {
        fclose($this->handle);
    }

    public function stream_read(int $count): string|false
    {
        return fread($this->handle, $count);
    }

    public function stream_write(string $data): int
    {
        return (int) fwrite($this->handle, $data);
    }

    public function stream_eof(): bool
    {
        return feof($this->handle);
    }

    public function stream_flush(): bool
    {
        return fflush($this->handle);
    }

    public function stream_seek(int $offset, int $whence = SEEK_SET): bool
    {
        return fseek($this->handle, $offset, $whence) === 0;
    }

    public function stream_tell(): int
    {
        return (int) ftell($this->handle);
    }

    public function stream_stat(): array|false
    {
        return $this->is_replaced ? Replacement::clearTime(fstat($this->handle)) : fstat($this->handle);
    }

    public function stream_truncate(int $size): bool
    {
        return ftruncate($this->handle, $size);
    }

    public function stream_lock(int $operation): bool
    {
        return $operation === 0 || flock($this->handle, $operation);
    }

    /** @return resource */
    public function stream_cast(int $_as)
    {
        return $this->handle;
    }

    public function stream_set_option(int $option, int $first, ?int $second): bool
    {
        return match ($option) {
            STREAM_OPTION_BLOCKING => stream_set_blocking($this->handle, $first !== 0),
            STREAM_OPTION_READ_TIMEOUT => stream_set_timeout($this->handle, $first, (int) $second),
            STREAM_OPTION_READ_BUFFER => stream_set_read_buffer($this->handle, (int) $second) === 0,
            STREAM_OPTION_WRITE_BUFFER => stream_set_write_buffer($this->handle, (int) $second) === 0,
            default => false,
        };
    }

    public function stream_metadata(string $path, int $option, mixed $value): bool
    {
        return self::native(static fn(): bool => match ($option) {
            STREAM_META_TOUCH => touch($path, ...$value),
            STREAM_META_OWNER, STREAM_META_OWNER_NAME => chown($path, $value),
            STREAM_META_GROUP, STREAM_META_GROUP_NAME => chgrp($path, $value),
            STREAM_META_ACCESS => chmod($path, $value),
            default => false,
        });
    }

    public function url_stat(string $path, int $flags): array|false
    {
        self::restore();

        try {
            if (($flags & STREAM_URL_STAT_LINK) !== 0) {
                return is_link($path) || file_exists($path) ? lstat($path) : false;
            }

            return file_exists($path) ? stat($path) : false;
        } finally {
            self::register();
        }
    }

    public function unlink(string $path): bool
    {
        $context = $this->context;

        return self::native(static fn(): bool => unlink($path, $context));
    }

    public function rename(string $from, string $to): bool
    {
        $context = $this->context;

        return self::native(static fn(): bool => rename($from, $to, $context));
    }

    public function mkdir(string $path, int $mode, int $options): bool
    {
        $context = $this->context;

        return self::native(static fn(): bool => mkdir($path, $mode, ($options & STREAM_MKDIR_RECURSIVE) !== 0, $context));
    }

    public function rmdir(string $path): bool
    {
        $context = $this->context;

        return self::native(static fn(): bool => rmdir($path, $context));
    }

    public function dir_opendir(string $path): bool
    {
        $context = $this->context;
        $handle = self::native(static fn() => opendir($path, $context));
        if ($handle === false) {
            return false;
        }

        $this->handle = $handle;

        return true;
    }

    public function dir_readdir(): string|false
    {
        return readdir($this->handle);
    }

    public function dir_rewinddir(): bool
    {
        rewinddir($this->handle);

        return true;
    }

    public function dir_closedir(): bool
    {
        closedir($this->handle);

        return true;
    }
}
