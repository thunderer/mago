<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function fclose;
use function feof;
use function fread;
use function fwrite;
use function hrtime;
use function stream_select;
use function stream_set_blocking;
use function stream_socket_accept;
use function stream_socket_client;
use function stream_socket_server;
use function strlen;
use function usleep;

final class Barrier
{
    private const CONNECTION_LIMIT = 10.0;

    private const WAIT_LIMIT = 1.0;

    private const PAUSE = 1_000;

    /** @var resource|null */
    private static $channel = null;

    private static int $missing = 0;

    public static function connect(string $socket, bool $leads): void
    {
        $channel = $leads ? self::accept($socket) : self::join($socket);
        if ($channel !== false) {
            stream_set_blocking($channel, false);
            self::$channel = $channel;
        }
    }

    public static function wait(): void
    {
        if (self::$channel === null) {
            return;
        }

        @fwrite(self::$channel, '.');
        ++self::$missing;
        $end = self::now() + self::WAIT_LIMIT;
        while (self::$missing > 0 && ($rest = $end - self::now()) > 0.0) {
            $read = [self::$channel];
            $write = $except = null;
            @stream_select($read, $write, $except, 0, (int) ($rest * 1e6));
            self::$missing -= strlen((string) fread(self::$channel, self::$missing));
            if (feof(self::$channel)) {
                fclose(self::$channel);
                self::$channel = null;

                return;
            }
        }
    }

    /** @return resource|false */
    private static function accept(string $socket)
    {
        $server = @stream_socket_server('unix://' . $socket);

        return $server === false ? false : @stream_socket_accept($server, self::CONNECTION_LIMIT);
    }

    /** @return resource|false */
    private static function join(string $socket)
    {
        $end = self::now() + self::CONNECTION_LIMIT;
        do {
            $channel = @stream_socket_client('unix://' . $socket);
            if ($channel !== false) {
                return $channel;
            }

            usleep(self::PAUSE);
        } while (self::now() < $end);

        return false;
    }

    private static function now(): float
    {
        return hrtime(true) / 1e9;
    }
}
