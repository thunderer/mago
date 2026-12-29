<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Closure;

use function file_get_contents;
use function json_decode;
use function putenv;
use function spl_autoload_register;
use function spl_autoload_unregister;

use const JSON_THROW_ON_ERROR;

final class Run
{
    public const VARIABLE = 'MAGO_MUTATE_RUN';

    /** @var array<string, string> */
    public const CLASSES = [
        __NAMESPACE__ . '\\Extension' => __DIR__ . '/extension.php',
        __NAMESPACE__ . '\\MutantExtension' => __DIR__ . '/mutant.php',
        __NAMESPACE__ . '\\Names' => __DIR__ . '/names.php',
        __NAMESPACE__ . '\\Issues' => __DIR__ . '/issues.php',
        __NAMESPACE__ . '\\Barrier' => __DIR__ . '/barrier.php',
        __NAMESPACE__ . '\\Probe' => __DIR__ . '/probe.php',
        __NAMESPACE__ . '\\Directories' => __DIR__ . '/directories.php',
        __NAMESPACE__ . '\\TemporaryFiles' => __DIR__ . '/temporary_files.php',
    ];

    /** @var array<string, mixed> */
    public static array $settings = [];

    private static ?Closure $loader = null;

    public static ?Preparation $preparation = null;

    public static function begin(string $path): void
    {
        self::$loader = self::load(...);
        spl_autoload_register(self::$loader);
        self::start($path);
    }

    public static function start(string $path): void
    {
        putenv(self::VARIABLE . '=' . $path);
        $_SERVER[self::VARIABLE] = $path;

        self::$settings = json_decode((string) file_get_contents($path), true, 8, JSON_THROW_ON_ERROR);
        if (self::$settings['children'] !== null) {
            require_once self::CLASSES[Directories::class];
            require_once self::CLASSES[TemporaryFiles::class];
            require_once self::CLASSES[Probe::class];

            Probe::start(self::$settings['report'], self::$settings['children'], self::$settings['observer']);
        }

        FileWrapper::start(self::$settings['includes'], self::$settings['reads'], self::$settings['narrow']);
    }

    public static function hide(): void
    {
        if (self::$loader === null) {
            return;
        }

        $loaders = Classes::getLoaders();
        if ($loaders === []) {
            return;
        }

        foreach ($loaders as $loader) {
            $loader->addClassMap(self::CLASSES);
        }

        spl_autoload_unregister(self::$loader);
        self::$loader = null;
    }

    public static function close(): void
    {
        foreach ([Names::class, Barrier::class] as $class) {
            self::load($class);
        }

        if (self::$loader !== null) {
            spl_autoload_unregister(self::$loader);
            self::$loader = null;
        }
    }

    private static function load(string $class): void
    {
        if (isset(self::CLASSES[$class])) {
            require_once self::CLASSES[$class];
        }
    }
}
