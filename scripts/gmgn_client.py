#!/usr/bin/env python3
"""
GMGN API 客户端 - 使用 cloudscraper 绕过 Cloudflare
供 Rust 后端通过子进程调用
"""

import sys
import json
import random
import time
import cloudscraper


class GmgnClient:
    BASE_URL = "https://gmgn.ai"

    def __init__(self):
        self._init_session()

    def _init_session(self):
        """初始化会话"""
        self.scraper = cloudscraper.create_scraper(
            browser={
                'browser': 'chrome',
                'platform': 'windows',
                'desktop': True
            }
        )
        self.scraper.headers.update({
            'accept': 'application/json, text/plain, */*',
            'accept-language': 'en-US,en;q=0.9,zh-CN;q=0.8,zh;q=0.7',
            'origin': 'https://gmgn.ai',
            'referer': 'https://gmgn.ai/',
        })

    def _request(self, url: str, max_retries: int = 3) -> dict:
        """发送请求，带重试逻辑"""
        last_error = None

        for attempt in range(max_retries):
            try:
                if attempt > 0:
                    self._init_session()
                    time.sleep(random.uniform(1, 3))

                response = self.scraper.get(url, timeout=30)

                if response.status_code == 403:
                    last_error = f"Cloudflare blocked (403), attempt {attempt + 1}"
                    continue

                if response.status_code != 200:
                    last_error = f"HTTP {response.status_code}"
                    continue

                content_type = response.headers.get('content-type', '')
                if 'text/html' in content_type:
                    last_error = "Received HTML instead of JSON (likely Cloudflare challenge)"
                    continue

                return response.json()

            except json.JSONDecodeError as e:
                last_error = f"JSON decode error: {e}"
            except Exception as e:
                last_error = str(e)

        raise Exception(last_error or "Unknown error")

    def get_trending_tokens(self, chain: str = "sol", timeframe: str = "1h", limit: int = 50) -> dict:
        """获取趋势代币"""
        url = f"{self.BASE_URL}/defi/quotation/v1/rank/{chain}/swaps/{timeframe}?orderby=swaps&direction=desc&limit={limit}"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", {}).get("rank", [])}
        except Exception as e:
            return {"success": False, "error": str(e)}

    def get_new_pairs(self, chain: str = "sol", limit: int = 50) -> dict:
        """获取新交易对"""
        url = f"{self.BASE_URL}/defi/quotation/v1/pairs/{chain}/new_pairs?limit={limit}&orderby=open_timestamp&direction=desc&filters[]=not_honeypot"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", {}).get("pairs", [])}
        except Exception as e:
            return {"success": False, "error": str(e)}

    def get_token_info(self, chain: str, address: str) -> dict:
        """获取代币信息"""
        url = f"{self.BASE_URL}/api/v1/token_info/{chain}/{address}"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", {})}
        except Exception as e:
            return {"success": False, "error": str(e)}

    def get_trending_wallets(self, chain: str = "sol", timeframe: str = "7d", tag: str = "smart_degen") -> dict:
        """获取趋势钱包"""
        url = f"{self.BASE_URL}/defi/quotation/v1/rank/{chain}/wallets/{timeframe}?tag={tag}&orderby=pnl_{timeframe}&direction=desc"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", {}).get("rank", [])}
        except Exception as e:
            return {"success": False, "error": str(e)}

    def get_wallet_info(self, chain: str, address: str, period: str = "7d") -> dict:
        """获取钱包信息"""
        url = f"{self.BASE_URL}/api/v1/smartmoney/{chain}/walletNew/{address}?period={period}"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", {})}
        except Exception as e:
            return {"success": False, "error": str(e)}

    def get_top_buyers(self, chain: str, address: str) -> dict:
        """获取代币顶级买家"""
        url = f"{self.BASE_URL}/defi/quotation/v1/tokens/top_buyers/{chain}/{address}"

        try:
            data = self._request(url)
            return {"success": True, "data": data.get("data", [])}
        except Exception as e:
            return {"success": False, "error": str(e)}


def main():
    """命令行入口"""
    if len(sys.argv) < 2:
        print(json.dumps({"success": False, "error": "Usage: gmgn_client.py <command> [args...]"}))
        sys.exit(1)

    client = GmgnClient()
    command = sys.argv[1]

    try:
        if command == "trending_tokens":
            chain = sys.argv[2] if len(sys.argv) > 2 else "sol"
            timeframe = sys.argv[3] if len(sys.argv) > 3 else "1h"
            limit = int(sys.argv[4]) if len(sys.argv) > 4 else 50
            result = client.get_trending_tokens(chain, timeframe, limit)

        elif command == "new_pairs":
            chain = sys.argv[2] if len(sys.argv) > 2 else "sol"
            limit = int(sys.argv[3]) if len(sys.argv) > 3 else 50
            result = client.get_new_pairs(chain, limit)

        elif command == "token_info":
            if len(sys.argv) < 4:
                result = {"success": False, "error": "Usage: token_info <chain> <address>"}
            else:
                chain = sys.argv[2]
                address = sys.argv[3]
                result = client.get_token_info(chain, address)

        elif command == "trending_wallets":
            chain = sys.argv[2] if len(sys.argv) > 2 else "sol"
            timeframe = sys.argv[3] if len(sys.argv) > 3 else "7d"
            tag = sys.argv[4] if len(sys.argv) > 4 else "smart_degen"
            result = client.get_trending_wallets(chain, timeframe, tag)

        elif command == "wallet_info":
            if len(sys.argv) < 4:
                result = {"success": False, "error": "Usage: wallet_info <chain> <address> [period]"}
            else:
                chain = sys.argv[2]
                address = sys.argv[3]
                period = sys.argv[4] if len(sys.argv) > 4 else "7d"
                result = client.get_wallet_info(chain, address, period)

        elif command == "top_buyers":
            if len(sys.argv) < 4:
                result = {"success": False, "error": "Usage: top_buyers <chain> <address>"}
            else:
                chain = sys.argv[2]
                address = sys.argv[3]
                result = client.get_top_buyers(chain, address)

        else:
            result = {"success": False, "error": f"Unknown command: {command}"}

        print(json.dumps(result, ensure_ascii=False))

    except Exception as e:
        print(json.dumps({"success": False, "error": str(e)}))
        sys.exit(1)


if __name__ == "__main__":
    main()
