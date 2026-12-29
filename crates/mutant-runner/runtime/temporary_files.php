<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function array_diff_key;
use function array_pop;
use function count;
use function is_dir;
use function is_link;
use function scandir;
use function sys_get_temp_dir;

final class TemporaryFiles
{
    private const MAXIMUM = 2_000;

    /** @var array<string, true> */
    private static array $files = [];

    public static function hasNew(): bool
    {
        $files = self::find();
        $has_new = array_diff_key($files, self::$files) !== [];
        self::$files = $files;

        return $has_new;
    }

    /** @return array<string, true> */
    private static function find(): array
    {
        $files = [];
        $directories = [sys_get_temp_dir()];
        while ($directories !== [] && count($files) < self::MAXIMUM) {
            $directory = array_pop($directories);
            foreach (@scandir($directory) ?: [] as $name) {
                if ($name === '.' || $name === '..') {
                    continue;
                }

                $path = $directory . '/' . $name;
                $files[$path] = true;
                if (is_dir($path) && !is_link($path)) {
                    $directories[] = $path;
                }
            }
        }

        return $files;
    }
}
