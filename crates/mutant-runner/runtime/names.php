<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use PHPUnit\Event\Code\Test;
use ReflectionClass;

final class Names
{
    /** @var array<string, string> */
    private static array $files = [];

    public static function getId(Test $test): string
    {
        return $test->id();
    }

    public static function getClass(string $class): string
    {
        return $class;
    }

    public static function getMethod(string $class, string $method): string
    {
        return $method;
    }

    public static function getFile(string $class): string
    {
        return self::$files[$class] ??= (string) (new ReflectionClass($class))->getFileName();
    }
}
