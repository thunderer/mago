<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function fgets;
use function fwrite;
use function stream_set_timeout;
use function stream_socket_client;

final class Directories
{
    private const LIMIT = 10;

    /** @var resource|null */
    private static $channel = null;

    public static function start(string $socket): void
    {
        $channel = @stream_socket_client('unix://' . $socket);
        if ($channel !== false) {
            stream_set_timeout($channel, self::LIMIT);
            self::$channel = $channel;
            self::observe('');
        }
    }

    public static function observe(string $test_file): void
    {
        if (self::$channel !== null && (@fwrite(self::$channel, $test_file . "\n") === false || fgets(self::$channel) === false)) {
            self::$channel = null;
        }
    }
}
