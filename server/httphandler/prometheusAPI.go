/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Jul 26 16:42:38 2023 +0800
 */
package httphandler

import (
	"fmt"
	"net/http/httputil"
	"net/url"

	"github.com/gin-gonic/gin"
)

func Query(curr *gin.Context) {
	remoteAddr := curr.GetString("query")
	if remoteAddr == "" {
		fmt.Println("get reverse dest failed!")
		return
	}
	url, err := url.Parse(remoteAddr)
	if err != nil {
		return
	}

	proxyAddr := httputil.NewSingleHostReverseProxy(url)

	curr.Request.Host = url.Host
	curr.Request.URL.Path = "api/v1/query" //请求API
	proxyAddr.ServeHTTP(curr.Writer, curr.Request)
}

func QueryRange(curr *gin.Context) {
	remoteAddr := curr.GetString("query_range")
	if remoteAddr == "" {
		fmt.Println("get reverse dest failed!")
		return
	}
	url, err := url.Parse(remoteAddr)
	if err != nil {
		return
	}

	proxyAddr := httputil.NewSingleHostReverseProxy(url)

	curr.Request.Host = url.Host
	curr.Request.URL.Path = "api/v1/query_range" //请求API
	proxyAddr.ServeHTTP(curr.Writer, curr.Request)
}

func Targets(curr *gin.Context) {
	remoteAddr := curr.GetString("targets")
	if remoteAddr == "" {
		fmt.Println("get reverse dest failed!")
		return
	}
	url, err := url.Parse(remoteAddr)
	if err != nil {
		return
	}

	proxyAddr := httputil.NewSingleHostReverseProxy(url)

	curr.Request.Host = url.Host
	curr.Request.URL.Path = "api/v1/targets" //请求API
	proxyAddr.ServeHTTP(curr.Writer, curr.Request)
}

func Alerts(curr *gin.Context) {
	remoteAddr := curr.GetString("alerts")
	if remoteAddr == "" {
		fmt.Println("get reverse dest failed!")
		return
	}
	url, err := url.Parse(remoteAddr)
	if err != nil {
		return
	}

	proxyAddr := httputil.NewSingleHostReverseProxy(url)

	curr.Request.Host = url.Host
	curr.Request.URL.Path = "api/v1/alerts" //请求API
	proxyAddr.ServeHTTP(curr.Writer, curr.Request)
}
