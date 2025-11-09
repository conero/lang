import React, { Component } from "react";

const language = ["C", "C++", "Java", "Python", "JavaScript"];

export default class HeaderCell extends Component {
  constructor(props) {
    super(props);
    // 状态控制
    this.state = {
      index: 0,
    };
  }

  // 模拟 componentDidMount（只执行一次）
  componentDidMount() {
    // 组件第一次渲染时执行
  }

  // 模拟 componentWillUnmount（清理函数）
  componentWillUnmount() {
    // 组件销毁时执行
  }

  // 模拟 componentDidUpdate（状态变化时执行）
  componentDidUpdate(prevProps, prevState) {
    // 监听数据变化
    if (prevState.index !== this.state.index) {
      console.log("index:", this.state.index);
    }
  }

  // 点击事件处理函数
  handleClick = () => {
    this.setState((prevState) => ({
      index: prevState.index + 1,
    }));
  };

  render() {
    const { title, todoDesc, size = 100, hiddenTitle = false } = this.props;
    const { index } = this.state;

    // 列表渲染
    const listItems = language.map((person) => <li key={person}>{person}</li>);

    return (
      <>
        {/* 条件渲染 */}
        {hiddenTitle ? <h3>{title}</h3> : null}
        <div>
          <button style={{ width: size }} onClick={this.handleClick}>
            {todoDesc}
          </button>
        </div>

        {/* 列表展示渲染 */}
        <ul>{listItems}</ul>
      </>
    );
  }
}
