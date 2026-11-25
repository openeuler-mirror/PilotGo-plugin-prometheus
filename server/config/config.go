/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2.
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Jul 26 16:42:38 2023 +0800
 */
package config

import (
	"fmt"
	"os"
	"time"

	"gitee.com/openeuler/PilotGo/sdk/logger"
	"gopkg.in/yaml.v2"
)

type PrometheusServer struct {
	Addr string `yaml:"addr"`
}

type HttpServer struct {
	Addr string `yaml:"addr"`
}

type MysqlDBInfo struct {
	HostName string `yaml:"host"`
	Port     int    `yaml:"port"`
	UserName string `yaml:"user"`
	Password string `yaml:"password"`
	DataBase string `yaml:"database"`
}

type Etcd struct {
	Endpoints   []string      `yaml:"endpoints"`
	ServiveName string        `yaml:"service_name"`
	Version     string        `yaml:"version"`
	DialTimeout time.Duration `yaml:"dialTimeout"`
	MenuName    string        `yaml:"menu_name"`
	Icon        string        `yaml:"icon"`
}

type ServerConfig struct {
	PrometheusServer *PrometheusServer `yaml:"prometheus_server"`
	HttpServer       *HttpServer       `yaml:"http_server"`
	Logopts          *logger.LogOpts   `yaml:"log"`
	Mysql            *MysqlDBInfo      `yaml:"mysql"`
	Etcd             *Etcd             `yaml:"etcd" mapstructure:"etcd"`
}

const config_file = "./config.yml"

var global_config ServerConfig

func Init() {
	err := readConfig(config_file, &global_config)
	if err != nil {
		fmt.Printf("%v", err)
		os.Exit(-1)
	}
}

func Config() *ServerConfig {
	return &global_config
}

func readConfig(filePath string, config interface{}) error {
	rawBytes, err := os.ReadFile(filePath)
	if err != nil {
		fmt.Printf("open %s failed! err = %s\n", filePath, err.Error())
		return err
	}

	err = yaml.Unmarshal(rawBytes, config)
	if err != nil {
		fmt.Printf("yaml Unmarshal %s failed!\n", string(rawBytes))
		return err
	}
	return nil
}
