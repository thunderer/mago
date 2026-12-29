<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Closure;
use Composer\Autoload\ClassLoader;
use ReflectionFunction;

use function array_flip;
use function array_keys;
use function array_map;
use function array_unique;
use function array_values;
use function basename;
use function class_exists;
use function in_array;
use function is_array;
use function method_exists;
use function realpath;
use function spl_autoload_functions;
use function spl_autoload_register;
use function spl_autoload_unregister;
use function str_ends_with;
use function str_starts_with;
use function strlen;
use function strtr;
use function substr;

use const DIRECTORY_SEPARATOR;

final class Classes
{
    /** @return list<ClassLoader> */
    public static function getLoaders(): array
    {
        if (!class_exists(ClassLoader::class, false)) {
            return [];
        }

        $loaders = method_exists(ClassLoader::class, 'getRegisteredLoaders') ? [...ClassLoader::getRegisteredLoaders()] : [];
        foreach (spl_autoload_functions() as $loader) {
            if (self::isComposer($loader) && !in_array($loader[0], $loaders, true)) {
                $loaders[] = $loader[0];
            }
        }

        return array_values($loaders);
    }

    public static function wrapOtherLoaders(): void
    {
        $loaders = spl_autoload_functions();
        foreach ($loaders as $loader) {
            spl_autoload_unregister($loader);
        }

        foreach ($loaders as $loader) {
            if (!self::isComposer($loader)) {
                $file = (new ReflectionFunction(Closure::fromCallable($loader)))->getFileName();
                $loader = Replacement::load(__DIR__ . '/loader.php', (string) $file)($loader);
            }

            spl_autoload_register($loader);
        }
    }

    /**
     * @param list<string> $files
     *
     * @return array<string, string>
     */
    public static function find(ClassLoader $loader, array $files): array
    {
        $classes = self::findMapped($loader, $files);
        foreach (self::findCandidates($loader, $files) as $class => $file) {
            if (!isset($classes[$class])) {
                $path = $loader->findFile($class);
                if ($path !== false && realpath($path) === $file) {
                    $classes[$class] = $path;
                }
            }
        }

        return $classes;
    }

    private static function isComposer(mixed $loader): bool
    {
        return is_array($loader) && $loader[0] instanceof ClassLoader;
    }

    /**
     * @param list<string> $files
     *
     * @return array<string, string>
     */
    private static function findMapped(ClassLoader $loader, array $files): array
    {
        $names = array_flip(array_map(basename(...), $files));
        $files = array_flip($files);
        $classes = [];
        foreach ($loader->getClassMap() as $class => $path) {
            if (isset($names[basename($path)]) && isset($files[(string) realpath($path)])) {
                $classes[$class] = $path;
            }
        }

        return $classes;
    }

    /**
     * @param list<string> $files
     *
     * @return iterable<string, string>
     */
    private static function findCandidates(ClassLoader $loader, array $files): iterable
    {
        $prefixes = $loader->getPrefixesPsr4();
        foreach ([...array_keys($prefixes), ''] as $prefix) {
            foreach (self::findNames($prefix === '' ? $loader->getFallbackDirsPsr4() : $prefixes[$prefix], $files) as $name => $file) {
                yield $prefix . strtr($name, DIRECTORY_SEPARATOR, '\\') => $file;
            }
        }

        $prefixes = $loader->getPrefixes();
        foreach ([...array_values($prefixes), $loader->getFallbackDirs()] as $directories) {
            foreach (self::findNames($directories, $files) as $name => $file) {
                yield strtr($name, DIRECTORY_SEPARATOR, '\\') => $file;
                yield strtr($name, DIRECTORY_SEPARATOR, '_') => $file;
            }
        }
    }

    /**
     * @param array<string> $directories
     * @param list<string> $files
     *
     * @return iterable<string, string>
     */
    private static function findNames(array $directories, array $files): iterable
    {
        foreach (array_unique($directories) as $directory) {
            $root = realpath($directory) . DIRECTORY_SEPARATOR;
            foreach ($files as $file) {
                if (str_starts_with($file, $root) && str_ends_with($file, '.php')) {
                    yield substr($file, strlen($root), -strlen('.php')) => $file;
                }
            }
        }
    }
}
