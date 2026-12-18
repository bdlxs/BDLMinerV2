#!/usr/bin/env python3
"""Local preview of the V3 pages with recorded, redacted readings (dev only).

Serves the pages like app/src/web.rs does, with fake API answers, so the
interface can be checked in a browser without flashing a board:
    python3 web/dev/preview.py [port] [en|fr]
"""
import json, random, sys, time
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from pathlib import Path

DEV = Path(__file__).resolve().parent
WEB = DEV.parent
ASSETS = {'style.css', 'common.js', 'dashboard.js', 'settings.js', 'log.js', 'icon-192.png', 'icon-512.png'}
PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8765
LANG = sys.argv[2] if len(sys.argv) > 2 else 'fr'
STATS = json.loads((DEV / 'stats.json').read_text())
STATS.pop('history', None)
START = time.time()
TYPES = {'.css': 'text/css', '.js': 'text/javascript', '.png': 'image/png'}


def page(title, body, script):
    header = (WEB / 'header.html').read_text()
    return ('<!doctype html><html lang="%s"><head><title>%s</title><meta charset="utf-8">'
            '<meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="dark">'
            '<link rel="icon" href="/assets/icon-192.png"><link rel="stylesheet" href="/assets/style.css">'
            '<script>const LANG=\'%s\';</script><script defer src="/assets/common.js"></script>'
            '<script defer src="/assets/%s.js"></script></head><body>%s%s</main></body></html>'
            % (LANG, title, LANG, script, header, (WEB / body).read_text()))


def stats():
    s = json.loads(json.dumps(STATS))
    up = time.time() - START
    s['uptime_s'] = int(s['uptime_s'] + up)
    s['total_hashes'] = s['total_hashes'] + 56.7 * up
    for e in s['engines']:
        e['rate'] *= random.uniform(0.98, 1.02)
    s['hashrate'] = sum(e['rate'] for e in s['engines'])
    s['hashrate_live'] = s['hashrate'] * random.uniform(0.98, 1.02)
    return s


class Handler(BaseHTTPRequestHandler):
    def send(self, body, kind='application/json', status=200):
        data = body.encode() if isinstance(body, str) else body
        self.send_response(status)
        self.send_header('Content-Type', kind)
        self.send_header('Cache-Control', 'no-store')
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.split('?')[0]
        if path == '/':
            return self.send(page('BDLMiner V3', 'dashboard.html', 'dashboard'), 'text/html; charset=utf-8')
        if path == '/settings':
            return self.send(page('BDLMiner V3 settings', 'settings.html', 'settings'), 'text/html; charset=utf-8')
        if path == '/log':
            return self.send(page('BDLMiner V3 log', 'log.html', 'log'), 'text/html; charset=utf-8')
        if path.startswith('/assets/'):
            # Only the files the firmware embeds: no path outside web/.
            name = path[len('/assets/'):]
            if name not in ASSETS:
                return self.send('Not found', 'text/plain', 404)
            f = WEB / name
            return self.send(f.read_bytes(), TYPES.get(f.suffix, 'application/octet-stream'))
        if path == '/api/stats':
            return self.send(json.dumps(stats()))
        if path == '/api/history':
            return self.send((DEV / 'history.json').read_text())
        if path == '/api/settings':
            return self.send((DEV / 'settings.json').read_text())
        if path == '/api/diagnostics':
            return self.send((DEV / 'diagnostics.json').read_text())
        if path == '/api/log':
            return self.send((DEV / 'log.txt').read_text(), 'text/plain')
        if path == '/api/pool/diagnostics':
            return self.send(json.dumps(STATS['pool_diagnostics']))
        if path == '/api/events':
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream')
            self.end_headers()
            try:
                while True:
                    self.wfile.write(('data: %s\n\n' % json.dumps(stats())).encode())
                    self.wfile.flush()
                    time.sleep(2)
            except (BrokenPipeError, ConnectionResetError):
                return
        self.send('Not found', 'text/plain', 404)

    def do_POST(self):
        self.send('Preview: nothing is changed', 'text/plain', 409)

    def log_message(self, *args):
        pass


print('http://127.0.0.1:%d/' % PORT)
ThreadingHTTPServer(('127.0.0.1', PORT), Handler).serve_forever()
