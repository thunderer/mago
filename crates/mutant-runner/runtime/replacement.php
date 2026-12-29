<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function array_pop;
use function explode;
use function fclose;
use function feof;
use function file_exists;
use function fopen;
use function fread;
use function fseek;
use function fstat;
use function ftell;
use function implode;
use function lstat;
use function realpath;
use function stat;
use function str_starts_with;
use function strlen;
use function substr;

use const SEEK_SET;
use const STREAM_URL_STAT_LINK;

final class Replacement
{
    public const SCHEME = 'mago-mutate';

    private const PREFIX = self::SCHEME . '://';

    private static ?string $file = null;

    /** @var resource|null */
    public $context;

    /** @var resource */
    private $handle;

    private bool $is_replaced = false;

    public static function load(string $file, string $path): mixed
    {
        self::$file = $file;

        try {
            return include self::getUrl($path);
        } finally {
            self::$file = null;
        }
    }

    public static function getUrl(string $path): string
    {
        return self::PREFIX . self::normalize($path);
    }

    /**
     * @param array<int|string, int>|false $status
     *
     * @return array<int|string, int>|false
     */
    public static function clearTime(array|false $status): array|false
    {
        return $status === false ? false : [9 => 0, 'mtime' => 0] + $status;
    }

    private static function normalize(string $path): string
    {
        if (!str_starts_with($path, '/')) {
            return (string) realpath($path);
        }

        $segments = [];
        foreach (explode('/', $path) as $segment) {
            if ($segment === '..') {
                array_pop($segments);
            } elseif ($segment !== '' && $segment !== '.') {
                $segments[] = $segment;
            }
        }

        return '/' . implode('/', $segments);
    }

    private static function getPath(string $url): string
    {
        return substr($url, strlen(self::PREFIX));
    }

    public function stream_open(string $url, string $mode, int $options, ?string &$opened_path): bool
    {
        $path = self::getPath($url);
        $replacement = ($options & FileWrapper::STREAM_OPEN_FOR_INCLUDE) !== 0 ? self::$file ?? FileWrapper::replace($path) : null;
        $handle = FileWrapper::native(static fn() => fopen($replacement ?? $path, $mode));
        if ($handle === false) {
            return false;
        }

        $this->handle = $handle;
        $this->is_replaced = $replacement !== null;
        $opened_path = $path;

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

    public function stream_eof(): bool
    {
        return feof($this->handle);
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
        return $this->is_replaced ? self::clearTime(fstat($this->handle)) : fstat($this->handle);
    }

    public function stream_set_option(int $_option, int $_first, ?int $_second): bool
    {
        return false;
    }

    public function url_stat(string $url, int $flags): array|false
    {
        $path = self::getPath($url);
        if (!file_exists($path)) {
            return false;
        }

        return ($flags & STREAM_URL_STAT_LINK) !== 0 ? lstat($path) : stat($path);
    }
}
