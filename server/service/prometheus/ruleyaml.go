/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Thu Oct 24 14:44:46 2024 +0800
 */
package initprometheus

import (
	"errors"
	"os"

	"gopkg.in/yaml.v2"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	"openeuler.org/PilotGo/prometheus-plugin/server/utils"
)

const ruleYaml = "/etc/prometheus/rules.yaml"

func TestingUpdateRule(ruleYAML *model.AlertRuleYaml) error { // 生成测试文件，验证这个文件的合规性
	filename := "/etc/prometheus/test.yaml"
	filePath, err := os.Create(filename)
	if err != nil {
		return errors.New("创建测试文件出错：" + err.Error())
	}
	defer filePath.Close()

	err = updateAlertRuleYaml(filename, ruleYAML)
	if err != nil {
		return err
	}

	err = os.Remove(filename)
	if err != nil {
		return errors.New("删除测试文件出错：" + err.Error())
	}
	return nil
}
func UpdateAlertYml(ruleYAML *model.AlertRuleYaml) error { // 更新文件，验证这个文件的合规性
	if err := backupPromAlertRuleYaml(); err != nil {
		return err
	}
	if err := updateAlertRuleYaml(ruleYaml, ruleYAML); err != nil {
		return rollBackPromAlertRuleYaml()
	}
	if err := reloadPrometheus(); err != nil {
		return rollBackPromAlertRuleYaml()
	}
	return nil
}

func updateAlertRuleYaml(ruleYAMLText string, ruleYAML *model.AlertRuleYaml) error {
	fnVal, err := os.OpenFile(ruleYAMLText, os.O_WRONLY|os.O_TRUNC, 0666)
	if err != nil {
		return err
	}
	defer fnVal.Close()
	yaml.FutureLineWrap()
	jsonEncoder := yaml.NewEncoder(fnVal)

	err = jsonEncoder.Encode(ruleYAML)
	if err != nil {
		return err
	}

	err = validityAlertRuleYaml(ruleYAMLText)
	if err != nil {
		return err
	}
	return nil
}
func validityAlertRuleYaml(ruleYAMLText string) error {
	cmdLine := "promtool check config /etc/prometheus/prometheus.yml"
	_, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if err != nil {
		return err
	}
	if len(stderrBuf) != 0 {
		return errors.New("prometheus配置文件有误:" + stderrBuf)
	}

	cmdRule := "promtool check rules " + ruleYAMLText
	_, _, stderrBuf, err = utils.RunCommand(cmdRule)
	if err != nil {
		return err
	}
	if len(stderrBuf) != 0 {
		return errors.New("告警规则配置文件有误:" + stderrBuf)
	}
	return nil
}

func backupPromAlertRuleYaml() error {
	cmdLine := "cp /etc/prometheus/rules.yaml /etc/prometheus/rules.yaml.bak"
	_, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if err != nil {
		return err
	}
	if len(stderrBuf) != 0 {
		return errors.New("备份告警规则文件有误:" + stderrBuf)
	}
	return nil
}
func rollBackPromAlertRuleYaml() error {
	cmdLine := "cp /etc/prometheus/rules.yaml.bak /etc/prometheus/rules.yaml"
	_, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if err != nil {
		return err
	}
	if len(stderrBuf) != 0 {
		return errors.New("恢复规则配置文件有误:" + stderrBuf)
	}
	return nil
}

var SetDelayTicker bool

func reloadPrometheus() error {
	cmdLine := "systemctl stop prometheus && systemctl start prometheus"
	_, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if err != nil {
		return err
	}
	if len(stderrBuf) != 0 {
		return errors.New("重启prometheus失败:" + stderrBuf)
	}
	SetDelayTicker = true
	return nil
}
