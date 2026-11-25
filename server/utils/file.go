/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan <zhanghan@kylinos.cn>
 * Date: Thu Aug 31 20:57:42 2023 +0800
 */
package utils

import (
	"io"
	"os"
)

// IsFileExist 判断文件是否存在
//
// 参数：
// filePath: 文件路径
//
// # IsFileExist 判断文件是否存在
//
// 参数：
// filePath string - 待判断的文件路径
//
// 返回值：
// bool - 如果文件存在返回true，否则返回false
func IsFileExist(absPath string) bool {
	_, err := os.Stat(absPath)
	return err == nil
}

// FileReadString 从指定文件路径中读取内容并返回字符串和错误
//
// 参数：
// filePath string - 文件路径
//
// 返回值：
// string - 读取到的文件内容
// error - 如果发生错误，则返回非nil的错误信息
func FileReadString(absPath string) (string, error) {
	fnVal, err := os.Open(absPath)
	defer func(file *os.File) {
		// ignore file close error
		file.Close()
	}(fnVal)
	if err != nil {
		return "", err
	}

	var queryResult []byte
	readBuffer := make([]byte, 1024*4)
	for {
		num, err := fnVal.Read(readBuffer)
		if err != nil {
			if err == io.EOF {
				if num != 0 {
					queryResult = append(queryResult, readBuffer[:num]...)
				}
				break
			}
			return "", err
		}
		queryResult = append(queryResult, readBuffer[:num]...)
	}
	return string(queryResult), nil
}

// FileSaveString 将字符串 data 保存到指定文件路径 filePath 中，返回可能发生的错误
//
// 参数：
// filePath string - 要保存的文件路径
// data string - 要保存的字符串
//
// 返回值：
// error - 保存过程中可能发生的错误，如果保存成功则返回 nil
func FileSaveString(absPath string, respData string) error {
	fnVal, err := os.OpenFile(absPath, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0666)
	if err != nil {
		return err
	}

	data_length := len(respData)
	sendCount := 0
	for {
		num, err := fnVal.WriteString(respData[sendCount:])
		if err != nil {
			return err
		}
		if num+sendCount >= data_length {
			sendCount += num
			break
		}
	}
	return nil
}
