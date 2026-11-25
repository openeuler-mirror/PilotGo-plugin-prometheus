/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Jul 26 16:42:38 2023 +0800
 */
package db

import (
	"database/sql"
	"fmt"

	"gorm.io/driver/mysql"
	"gorm.io/gorm"
	"gorm.io/gorm/schema"
	"openeuler.org/PilotGo/prometheus-plugin/server/config"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
)

var MySQL *gorm.DB

var Url string

type MysqlManager struct {
	ip       string
	port     int
	userName string
	passWord string
	dbName   string
	db       *gorm.DB
}

func MysqldbInit(serverConf *config.MysqlDBInfo) error {
	err := ensureDatabase(serverConf)
	if err != nil {
		return err
	}
	_, err = mysqlInit(
		serverConf.HostName,
		serverConf.UserName,
		serverConf.Password,
		serverConf.DataBase,
		serverConf.Port)
	if err != nil {
		return err
	}

	MySQL.AutoMigrate(&model.PrometheusTarget{})
	MySQL.AutoMigrate(&model.Rule{})
	MySQL.AutoMigrate(&model.RuleTarget{})
	MySQL.AutoMigrate(&model.Alert{})

	return nil
}

func mysqlInit(ipFilter, username, userPass, dbname string, hostPort int) (*MysqlManager, error) {
	itemMap := &MysqlManager{
		ip:       ipFilter,
		port:     hostPort,
		userName: username,
		passWord: userPass,
		dbName:   dbname,
	}
	Url = fmt.Sprintf("%s:%s@(%s:%d)/%s?charset=utf8mb4&parseTime=true",
		itemMap.userName,
		itemMap.passWord,
		itemMap.ip,
		itemMap.port,
		itemMap.dbName)

	var err error
	itemMap.db, err = gorm.Open(mysql.Open(Url), &gorm.Config{
		NamingStrategy: schema.NamingStrategy{
			SingularTable: true,
		},
	})
	if err != nil {
		return nil, err
	}
	MySQL = itemMap.db

	var gormDB *sql.DB
	if gormDB, err = itemMap.db.DB(); err != nil {
		return nil, err
	}

	gormDB.SetMaxIdleConns(10)
	gormDB.SetMaxOpenConns(100)

	return itemMap, nil
}
func ensureDatabase(serverConf *config.MysqlDBInfo) error {
	Url := fmt.Sprintf("%s:%s@(%s:%d)/?charset=utf8mb4&parseTime=true",
		serverConf.UserName,
		serverConf.Password,
		serverConf.HostName,
		serverConf.Port)
	gormDB, err := gorm.Open(mysql.Open(Url))
	if err != nil {
		return err
	}

	creatDataBase := "CREATE DATABASE IF NOT EXISTS " + serverConf.DataBase + " DEFAULT CHARSET utf8 COLLATE utf8_general_ci"
	gormDB.Exec(creatDataBase)

	dbInst, err := gormDB.DB()
	if err != nil {
		return err
	}
	if err = dbInst.Close(); err != nil {
		return err
	}
	return nil
}
