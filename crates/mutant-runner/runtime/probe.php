<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function array_fill_keys;
use function array_flip;
use function array_keys;
use function array_map;
use function count;
use function explode;
use function file_put_contents;
use function fopen;
use function fstat;
use function getmypid;
use function getrusage;
use function hrtime;
use function ini_get;
use function json_decode;
use function json_encode;
use function max;
use function memory_get_peak_usage;
use function register_shutdown_function;
use function rtrim;
use function stream_get_contents;
use function strlen;

use const FILE_APPEND;
use const JSON_INVALID_UTF8_SUBSTITUTE;
use const JSON_THROW_ON_ERROR;
use const JSON_UNESCAPED_SLASHES;
use const LOCK_EX;

function hit(int $id): void
{
    Probe::$hits[$id] = true;
}

final class Probe
{
    private const JSON_FLAGS = JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_SLASHES;

    /** @var array<int, true> */
    public static array $hits = [];

    private static string $report;

    private static string $children;

    private static string $observer;

    /** @var resource */
    private static $children_handle;

    private static int $children_offset = 0;

    private static ?int $main = null;

    /** @var list<array{id: string, file: string, class: ?string, method: ?string, depends: list<array{string, ?string}>, duration: int, cpu_time: int, status: string, leaves_files: bool}> */
    private static array $tests = [];

    /** @var array<int, array<int, true>> */
    private static array $reached = [];

    /** @var array<int, true> */
    private static array $outside = [];

    /** @var array<int, true> */
    private static array $loading = [];

    /** @var array<int, true> */
    private static array $fixture = [];

    /** @var array<string, true> */
    private static array $missed = [];

    private static ?string $class = null;

    private static bool $open = false;

    private static int $started = 0;

    private static int $started_cpu = 0;

    private static int $idle = 0;

    private static int $idle_cpu = 0;

    private static int $ended = 0;

    private static int $pause = 0;

    private static int $loading_cpu = 0;

    private static int $ended_cpu = 0;

    private static int $pause_cpu = 0;

    private static ?string $unobserved = null;

    private static bool $is_limited = false;

    public static function start(string $report, string $children, string $observer): void
    {
        self::$report = $report;
        self::$children = $children;
        self::$observer = $observer;
        self::$children_handle = fopen($children, 'rb');

        register_shutdown_function(static function (): void {
            if (self::$main !== getmypid()) {
                FileWrapper::native(static fn() => file_put_contents(
                    self::$children,
                    json_encode([array_keys(self::$hits), FileWrapper::missed()], self::JSON_FLAGS) . "\n",
                    FILE_APPEND | LOCK_EX,
                ));
            }
        });
    }

    public static function record(): void
    {
        self::$main = (int) getmypid();
        self::$is_limited = (int) ini_get('memory_limit') !== -1;
        self::collectChildren();
        self::$loading = self::$hits;
        Directories::start(self::$observer);
        FileWrapper::markChildren();
    }

    public static function beginExecution(): void
    {
        self::collectChildren();
        self::$outside += self::$hits;
        self::$hits = [];
        self::$idle = hrtime(true);
        self::$idle_cpu = self::$ended_cpu = self::$loading_cpu = self::getCpuTime();
    }

    /**
     * @param list<array{string, ?string}> $depends
     */
    public static function beginTest(string $id, string $file, ?string $class, ?string $method, array $depends): void
    {
        if ($file !== self::$unobserved) {
            self::observe();
        }

        self::$unobserved = $file;
        if ($class !== self::$class) {
            TemporaryFiles::hasNew();
        }

        $started = hrtime(true);
        $started_cpu = self::getCpuTime();
        $ended_cpu = self::$open ? $started_cpu : self::$ended_cpu;

        self::endTest();
        self::$pause_cpu += $started_cpu - $ended_cpu;

        if (self::$ended !== 0) {
            self::$pause = max(self::$pause, $started - self::$ended);
        }

        if ($class === null || $class !== self::$class) {
            self::$fixture = [];
        }

        self::$fixture += self::$hits;
        self::$hits = [];

        if (self::collectChildren()) {
            $started = self::$idle;
            $started_cpu = self::$idle_cpu;
        }

        self::$class = $class;
        self::$open = true;
        self::$started = $started;
        self::$started_cpu = $started_cpu;
        self::$tests[] = [
            'id' => $id,
            'file' => $file,
            'class' => $class,
            'method' => $method,
            'depends' => $depends,
            'duration' => 0,
            'cpu_time' => 0,
            'status' => 'unknown',
            'leaves_files' => false,
        ];
    }

    /**
     * @param list<array{string, ?string}> $depends
     */
    public static function mark(string $status, string $id, string $file, ?string $class, ?string $method, array $depends): void
    {
        self::ensureTest($id, $file, $class, $method, $depends);
        self::$tests[count(self::$tests) - 1]['status'] = $status;
    }

    /**
     * @param list<array{string, ?string}> $depends
     */
    public static function finishTest(string $id, string $file, ?string $class, ?string $method, array $depends): void
    {
        self::ensureTest($id, $file, $class, $method, $depends);
        self::endTest();
    }

    public static function finishSuite(bool $is_class): void
    {
        self::endTest();
        self::collectChildren();

        $test = count(self::$tests) - 1;
        if ($test < 0) {
            self::$outside += self::$hits;
        } else {
            self::reach($test, self::$hits);
        }

        self::$hits = [];
        if ($is_class) {
            self::observe();
        }

        self::$idle = hrtime(true);
        self::$idle_cpu = self::getCpuTime();
    }

    public static function finishExecution(): void
    {
        self::endTest();
        self::$outside += self::$hits;
        self::$hits = [];
        self::observe();

        $peak = memory_get_peak_usage(true);
        $report = json_encode([
            'tests' => self::$tests,
            'reached' => (object) array_map(static fn(array $tests): array => array_keys($tests), self::$reached),
            'outside' => array_keys(self::$outside),
            'loading' => array_keys(self::$loading),
            'longest_pause' => self::$pause,
            'loading_cpu_time' => self::$loading_cpu,
            'pause_cpu_time' => self::$pause_cpu,
            'memory' => ['is_limited' => self::$is_limited, 'peak' => $peak],
            'missed' => array_keys(self::$missed + array_flip(FileWrapper::missed())),
        ], self::JSON_FLAGS);

        FileWrapper::native(static fn() => file_put_contents(self::$report, $report));
    }

    /**
     * @param list<array{string, ?string}> $depends
     */
    private static function ensureTest(string $id, string $file, ?string $class, ?string $method, array $depends): void
    {
        if (!self::$open || self::$tests[count(self::$tests) - 1]['id'] !== $id) {
            self::beginTest($id, $file, $class, $method, $depends);
        }
    }

    private static function endTest(): void
    {
        if (!self::$open) {
            return;
        }

        self::$open = false;
        self::collectChildren();

        $now = hrtime(true);
        $now_cpu = self::getCpuTime();
        $test = count(self::$tests) - 1;
        self::$tests[$test]['duration'] = $now - self::$started;
        self::$tests[$test]['cpu_time'] = $now_cpu - self::$started_cpu;
        self::reach($test, self::$hits + self::$fixture);
        self::$hits = [];
        self::$tests[$test]['leaves_files'] = TemporaryFiles::hasNew();
        self::$idle = self::$ended = hrtime(true);
        self::$idle_cpu = self::$ended_cpu = self::getCpuTime();
    }

    private static function getCpuTime(): int
    {
        $time = 0;
        foreach ([getrusage(), getrusage(1)] as $usage) {
            foreach (['ru_utime', 'ru_stime'] as $kind) {
                $time += (($usage["$kind.tv_sec"] ?? 0) * 1_000_000_000) + (($usage["$kind.tv_usec"] ?? 0) * 1_000);
            }
        }

        return $time;
    }

    private static function observe(): void
    {
        if (self::$unobserved !== null) {
            Directories::observe(self::$unobserved);
            self::$unobserved = null;
        }
    }

    /** @param array<int, true> $hits */
    private static function reach(int $test, array $hits): void
    {
        foreach ($hits as $id => $_) {
            self::$reached[$id][$test] = true;
        }
    }

    private static function collectChildren(): bool
    {
        if (fstat(self::$children_handle)['size'] <= self::$children_offset) {
            return false;
        }

        $content = (string) stream_get_contents(self::$children_handle, null, self::$children_offset);
        self::$children_offset += strlen($content);

        foreach (explode("\n", rtrim($content)) as $line) {
            [$hits, $missed] = json_decode($line, true, 8, JSON_THROW_ON_ERROR);
            self::$hits += array_fill_keys($hits, true);
            self::$missed += array_fill_keys($missed, true);
        }

        return true;
    }
}
