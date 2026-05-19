<?php
/**
 * /id-relay/send.php — mail relay endpoint on tkawen.online.
 *
 * Called by the Rust id.tkawen.com binary to send magic links via the
 * warmed-up tkawen.online SMTP. Authenticates the request via HMAC-SHA256
 * of the request body, using a shared MAIL_RELAY_SECRET.
 *
 * Headers:
 *   X-TKAWEN-Auth: hex(hmac_sha256(body, secret))
 *
 * Body (JSON):
 *   { "to": "user@example.com", "link": "https://id.tkawen.com/verify?t=..." }
 */
declare(strict_types=1);
header_remove('X-Powered-By');
header('Content-Type: application/json; charset=utf-8');

const RELAY_SECRET_FILE = __DIR__ . '/../mystoq-invite/.secret';
$cfg = [];
if (file_exists(RELAY_SECRET_FILE)) {
    foreach (explode("\n", trim((string)file_get_contents(RELAY_SECRET_FILE))) as $line) {
        $line = trim($line);
        if ($line === '' || $line[0] === '#' || strpos($line, '=') === false) continue;
        [$k, $v] = explode('=', $line, 2);
        $cfg[trim($k)] = trim($v);
    }
}
$relay_secret = $cfg['MAIL_RELAY_SECRET'] ?? '';
if (!$relay_secret) {
    http_response_code(500);
    exit(json_encode(['ok' => false, 'error' => 'relay disabled']));
}

if ($_SERVER['REQUEST_METHOD'] !== 'POST') {
    http_response_code(405);
    exit(json_encode(['ok' => false, 'error' => 'POST only']));
}

$raw = (string)file_get_contents('php://input');
$client_sig = $_SERVER['HTTP_X_TKAWEN_AUTH'] ?? '';
$expected = hash_hmac('sha256', $raw, $relay_secret);
if (!hash_equals($expected, $client_sig)) {
    http_response_code(403);
    exit(json_encode(['ok' => false, 'error' => 'bad signature']));
}

$payload = json_decode($raw, true);
$to = filter_var($payload['to'] ?? '', FILTER_VALIDATE_EMAIL);
$link = (string)($payload['link'] ?? '');
if (!$to || !preg_match('#^https://id\.tkawen\.com/verify\?t=[A-Za-z0-9_\-.]+$#', $link)) {
    http_response_code(400);
    exit(json_encode(['ok' => false, 'error' => 'invalid payload']));
}

$subject_enc = '=?UTF-8?B?' . base64_encode('🔐 رابط الدخول إلى TKAWEN') . '?=';
$body = "السلام عليكم،\n\n"
    . "اضغط الرابط التالي لتسجيل الدخول إلى TKAWEN. صالح لـ 10 دقائق فقط:\n\n"
    . $link . "\n\n"
    . "إن لم تكن أنت من طلب هذا الرابط، تجاهل هذه الرسالة.\n\n"
    . "— TKAWEN\n";
$headers = "From: TKAWEN <noreply@tkawen.online>\r\n"
    . "Reply-To: yaakoub@tkawen.com\r\n"
    . "X-Mailer: TKAWEN-ID-Relay\r\n"
    . "MIME-Version: 1.0\r\n"
    . "Content-Type: text/plain; charset=UTF-8\r\n"
    . "Content-Transfer-Encoding: 8bit\r\n";

$ok = @mail($to, $subject_enc, $body, $headers, '-fnoreply@tkawen.online');

@file_put_contents(__DIR__ . '/sso-relay.log',
    sprintf("%s\t%s\t%s\n", date('c'), $to, $ok ? 'ok' : 'FAIL'),
    FILE_APPEND | LOCK_EX
);

echo json_encode(['ok' => $ok]);
