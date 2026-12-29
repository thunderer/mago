<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Composer\Autoload\ClassLoader;
use PHPUnit\TextUI\Configuration\PhpHandler;
use PHPUnit\TextUI\XmlConfiguration\Loader;
use ReflectionClass;

use function array_column;
use function array_filter;
use function array_keys;
use function array_map;
use function class_exists;
use function clearstatcache;
use function count;
use function defined;
use function dirname;
use function fclose;
use function fgets;
use function file_get_contents;
use function file_put_contents;
use function function_exists;
use function fwrite;
use function get_declared_classes;
use function get_declared_interfaces;
use function get_declared_traits;
use function get_defined_functions;
use function get_included_files;
use function getmypid;
use function hrtime;
use function ini_get;
use function ini_set;
use function interface_exists;
use function is_file;
use function json_decode;
use function json_encode;
use function microtime;
use function min;
use function mt_srand;
use function pcntl_fork;
use function pcntl_sigprocmask;
use function pcntl_sigtimedwait;
use function pcntl_waitpid;
use function pcntl_wexitstatus;
use function pcntl_wifexited;
use function pcntl_wtermsig;
use function posix_kill;
use function posix_setpgid;
use function preg_match;
use function realpath;
use function register_shutdown_function;
use function spl_autoload_register;
use function spl_autoload_unregister;
use function str_starts_with;
use function stream_select;
use function stream_set_timeout;
use function stream_socket_client;
use function stream_socket_pair;
use function time;
use function trait_exists;
use function usleep;

use const ARRAY_FILTER_USE_KEY;
use const JSON_INVALID_UTF8_SUBSTITUTE;
use const JSON_THROW_ON_ERROR;
use const JSON_UNESCAPED_SLASHES;
use const SIG_BLOCK;
use const SIG_SETMASK;
use const SIGCHLD;
use const SIGKILL;
use const STREAM_IPPROTO_IP;
use const STREAM_PF_UNIX;
use const STREAM_SOCK_STREAM;
use const WNOHANG;

final class Server
{
    private const JSON_FLAGS = JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_SLASHES;

    private const FUNCTIONS = [
        'pcntl_fork',
        'pcntl_sigprocmask',
        'pcntl_waitpid',
        'pcntl_wexitstatus',
        'pcntl_wifexited',
        'pcntl_wtermsig',
        'posix_kill',
        'posix_setpgid',
    ];

    private const PHPUNIT_CLASS = '/^(?:PHPUnit|SebastianBergmann|PharIo|TheSeer|DeepCopy|PhpParser)\\\\/';

    private const IDLE_LIMIT = 100_000_000;

    private const LONGEST_PAUSE = 0.5;

    private const SHORTEST_PAUSE = 1_000;

    /** @var resource */
    private static $channel;

    private static string $phpunit;

    private static string $configuration;

    private static bool $is_ready = false;

    private static bool $is_prepared = false;

    /** @var array<int, array{int, resource}> */
    private static array $prepared = [];

    public static function run(string $address, string $phpunit, string $configuration, string $state, string $stage): void
    {
        self::$channel = stream_socket_client('unix://' . $address);
        self::$phpunit = $phpunit;
        self::$configuration = $configuration;
        stream_set_timeout(self::$channel, self::IDLE_LIMIT);

        foreach (self::FUNCTIONS as $function) {
            if (!function_exists($function)) {
                self::send(['failed' => "The function `{$function}()` is not available in PHP."]);

                exit(1);
            }
        }

        if (!is_file($state) && self::receive()) {
            register_shutdown_function(static fn() => self::describe($state));

            return;
        }

        fgets(self::$channel);
        self::boot(json_decode((string) file_get_contents($state), true, 8, JSON_THROW_ON_ERROR), $stage);
        self::$is_ready = true;
        self::send(['ready' => ['files' => array_map(realpath(...), get_included_files()), 'functions' => get_defined_functions()['user']]]);

        while (!self::receive()) {
        }
    }

    private static function receive(): bool
    {
        $line = fgets(self::$channel);
        if ($line === false) {
            posix_kill((int) getmypid(), SIGKILL);
        }

        $request = json_decode($line, true, 8, JSON_THROW_ON_ERROR);
        ['run' => $run, 'filter' => $filter, 'limit' => $limit] = $request;
        $prepare = $request['prepare'] ?? null;
        $prepared = $request['prepared'] ?? null;
        $discard = $request['discard'] ?? null;

        if ($discard !== null) {
            self::discard($discard);
        }

        if ($prepared !== null && isset(self::$prepared[$prepared])) {
            self::forward(self::$prepared[$prepared][1], $line);

            return false;
        }

        [$near, $far] = $prepare === null
            ? [null, null]
            : (stream_socket_pair(STREAM_PF_UNIX, STREAM_SOCK_STREAM, STREAM_IPPROTO_IP) ?: [null, null]);

        pcntl_sigprocmask(SIG_BLOCK, [SIGCHLD], $signals);
        $process = pcntl_fork();
        if ($process === 0) {
            posix_setpgid(0, 0);
            pcntl_sigprocmask(SIG_SETMASK, $signals);
            foreach ([self::$channel, $near, ...array_column(self::$prepared, 1)] as $channel) {
                if ($channel !== null) {
                    fclose($channel);
                }
            }

            self::$prepared = [];
            $_SERVER['REQUEST_TIME'] = time();
            $_SERVER['REQUEST_TIME_FLOAT'] = microtime(true);
            mt_srand();
            clearstatcache();
            if (!self::$is_prepared) {
                self::setArguments($filter);
                if ($far !== null) {
                    stream_set_timeout($far, self::IDLE_LIMIT);
                    Run::$preparation = new Preparation($far, $prepare['is_early'], static fn(array $code): bool => self::serve($far, $code));
                }

                self::$is_ready ? Run::start($run) : Run::begin($run);
            }

            return true;
        }

        if ($far !== null) {
            fclose($far);
            stream_set_timeout($near, self::IDLE_LIMIT);
        }

        if ($process === -1) {
            self::send(['failed' => 'PHP cannot start a child process.']);
        } else {
            posix_setpgid($process, $process);
            self::send(['child' => $process]);
            $answer = self::wait($process, (float) $limit, $near);
            if ($answer === null) {
                self::$prepared[$prepare['id']] = [$process, $near];
                $near = null;
            } else {
                posix_kill(-$process, SIGKILL);
                self::send($answer);
            }
        }

        if ($near !== null) {
            fclose($near);
        }

        pcntl_sigprocmask(SIG_SETMASK, $signals);

        return false;
    }

    /**
     * @param resource $channel
     * @param array{files: list<string>, methods: list<string>, classes: list<string>} $code
     */
    private static function serve($channel, array $code): bool
    {
        self::$channel = $channel;
        self::send(['paused' => $code]);

        $line = fgets($channel);
        if ($line === false) {
            posix_kill((int) getmypid(), SIGKILL);
        }

        if (!json_decode($line, true, 8, JSON_THROW_ON_ERROR)['accepted']) {
            return false;
        }

        self::$is_prepared = true;
        while (!self::receive()) {
        }

        return true;
    }

    /** @param resource $channel */
    private static function forward($channel, string $line): void
    {
        fwrite($channel, $line);

        do {
            $answer = fgets($channel);
            if ($answer === false) {
                self::send(['failed' => 'The prepared process stopped.']);

                return;
            }

            fwrite(self::$channel, $answer);
        } while (str_starts_with($answer, '{"child"'));
    }

    private static function discard(int $id): void
    {
        [$process, $channel] = self::$prepared[$id];
        unset(self::$prepared[$id]);
        posix_kill(-$process, SIGKILL);
        pcntl_waitpid($process, $status);
        fclose($channel);
    }

    /**
     * @param resource|null $prepared
     *
     * @return string|array<string, int|string>|null
     */
    private static function wait(int $process, float $limit, $prepared): string|array|null
    {
        $end = (hrtime(true) / 1e9) + $limit;
        while (($result = pcntl_waitpid($process, $status, WNOHANG)) === 0) {
            $rest = $end - (hrtime(true) / 1e9);
            if ($rest <= 0.0 || self::isReadable(self::$channel, 0.0)) {
                posix_kill(-$process, SIGKILL);
                pcntl_waitpid($process, $status);

                return 'timed-out';
            }

            if ($prepared === null) {
                self::pause(min($rest, self::LONGEST_PAUSE));
            } elseif (self::isReadable($prepared, min($rest, self::LONGEST_PAUSE))) {
                if (self::isAccepted($prepared)) {
                    return null;
                }

                $prepared = null;
            }
        }

        if ($result === -1) {
            return ['failed' => 'PHP cannot wait for a child process.'];
        }

        return pcntl_wifexited($status) ? ['exited' => pcntl_wexitstatus($status)] : ['killed' => pcntl_wtermsig($status)];
    }

    /** @param resource $prepared */
    private static function isAccepted($prepared): bool
    {
        $line = fgets($prepared);
        if ($line === false) {
            return false;
        }

        fwrite(self::$channel, $line);
        $answer = (string) fgets(self::$channel);
        fwrite($prepared, $answer);

        return json_decode($answer, true, 8, JSON_THROW_ON_ERROR)['accepted'];
    }

    private static function pause(float $seconds): void
    {
        if (function_exists('pcntl_sigtimedwait')) {
            @pcntl_sigtimedwait([SIGCHLD], $information, 0, (int) ($seconds * 1e9));
        } else {
            usleep(self::SHORTEST_PAUSE);
        }
    }

    /** @param resource $channel */
    private static function isReadable($channel, float $seconds): bool
    {
        $read = [$channel];
        $write = $except = null;

        return stream_select($read, $write, $except, 0, (int) ($seconds * 1e6)) === 1;
    }

    private static function setArguments(?string $filter): void
    {
        $arguments = [self::$phpunit, '--configuration', self::$configuration, '--colors=never'];

        if ($filter !== null) {
            $arguments[] = '--filter';
            $arguments[] = $filter;
        }

        $GLOBALS['argv'] = $_SERVER['argv'] = $arguments;
        $GLOBALS['argc'] = $_SERVER['argc'] = count($arguments);
        foreach (['PHP_SELF', 'SCRIPT_NAME', 'SCRIPT_FILENAME', 'PATH_TRANSLATED'] as $name) {
            $_SERVER[$name] = self::$phpunit;
        }
    }

    private static function describe(string $state): void
    {
        $files = [];
        foreach ([...get_declared_interfaces(), ...get_declared_traits(), ...get_declared_classes()] as $class) {
            $reflection = new ReflectionClass($class);
            if (preg_match(self::PHPUNIT_CLASS, $class) === 1 && !$reflection->isAnonymous()) {
                $files[$class] = (string) $reflection->getFileName();
            }
        }

        $description = json_encode([
            'autoloader' => self::findAutoloader(),
            'files' => array_filter($files, static fn(string $class): bool => self::isComplete(new ReflectionClass($class), $files), ARRAY_FILTER_USE_KEY),
        ], self::JSON_FLAGS);

        FileWrapper::native(static fn() => file_put_contents($state, $description));
    }

    private static function findAutoloader(): ?string
    {
        if (defined('PHPUNIT_COMPOSER_INSTALL')) {
            return PHPUNIT_COMPOSER_INSTALL;
        }

        return class_exists(ClassLoader::class, false)
            ? dirname((string) (new ReflectionClass(ClassLoader::class))->getFileName(), 2) . '/autoload.php'
            : null;
    }

    /**
     * @param ReflectionClass<object> $class
     * @param array<string, string> $files
     */
    private static function isComplete(ReflectionClass $class, array $files): bool
    {
        if ($class->isInternal()) {
            return true;
        }

        if (!isset($files[$class->name])) {
            return false;
        }

        foreach ([$class->getParentClass(), ...$class->getInterfaces(), ...$class->getTraits()] as $relative) {
            if ($relative !== false && !self::isComplete($relative, $files)) {
                return false;
            }
        }

        return true;
    }

    /** @param array{autoloader: ?string, files: array<string, string>} $state */
    private static function boot(array $state, string $stage): void
    {
        if ($state['autoloader'] === null) {
            self::send(['failed' => 'PHPUnit does not use the autoloader of Composer.']);

            exit(1);
        }

        $files = $state['files'] + Run::CLASSES;
        $loader = static function (string $class) use ($files): void {
            if (isset($files[$class])) {
                require_once $files[$class];
            }
        };
        spl_autoload_register($loader);
        foreach ([...array_keys($state['files']), MutantExtension::class, Names::class] as $class) {
            class_exists($class) || interface_exists($class) || trait_exists($class);
        }

        spl_autoload_unregister($loader);
        FileWrapper::skip(dirname($state['autoloader']) . '/composer/autoload_classmap.php');

        if ($stage !== 'project') {
            return;
        }

        if (!ini_get('date.timezone')) {
            ini_set('date.timezone', 'UTC');
        }

        require $state['autoloader'];

        $configuration = (new Loader())->load(self::$configuration);
        (new PhpHandler())->handle($configuration->php());
        if ($configuration->phpunit()->hasBootstrap()) {
            include_once $configuration->phpunit()->bootstrap();
        }
    }

    /** @param string|array<string, int|string|list<string>> $answer */
    private static function send(string|array $answer): void
    {
        fwrite(self::$channel, json_encode($answer, self::JSON_FLAGS) . "\n");
    }
}
