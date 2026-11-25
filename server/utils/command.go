/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Tue Oct 10 17:53:11 2023 +0800
 */
package utils

import (
	"io"
	"os/exec"
)

func RunCommand(str string) (int, string, string, error) {
	cmdLine := exec.Command("/bin/bash", "-c", "export LANG=en_US.utf8 ; "+str)

	StdoutPipe, err := cmdLine.StdoutPipe()
	if err != nil {
		return 0, "", "", err
	}

	StderrPipe, err := cmdLine.StderrPipe()
	if err != nil {
		return 0, "", "", err
	}

	exitCodeNum := 0
	err = cmdLine.Start()
	if err != nil {
		return 0, "", "", err
	}

	b1, err := io.ReadAll(StdoutPipe)
	if err != nil {
		return 0, "", "", err
	}
	stdoutBuf := string(b1)

	b2, err := io.ReadAll(StderrPipe)
	if err != nil {
		return 0, "", "", err
	}
	stderrBuf := string(b2)

	err = cmdLine.Wait()
	if err != nil {
		elem, ok := err.(*exec.ExitError)
		if !ok {
			return 0, "", "", err
		}
		exitCodeNum = elem.ExitCode()
	}

	return exitCodeNum, stdoutBuf, stderrBuf, nil
}
