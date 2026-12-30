import { expect, it } from "vitest";
import "@testing-library/jest-dom/vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { LinalgSolverOperation } from "../../../features/linalg/ops/LinalgSolverOperation";

it("LUを計算し、演算を切り替えると古い結果が消える", async () => {
    const user = userEvent.setup();
    const { rerender } = render(
        <LinalgSolverOperation mode="lu" coeffType="numeric" group="unary" />
    );
    await user.click(screen.getByRole("button", { name: "計算する" }));
    await screen.findByText(/^L = /, { selector: "annotation" }, { timeout: 10000 });
    expect(screen.getByText(/^U = /, { selector: "annotation" }).textContent).toContain("1 & 0");
    rerender(<LinalgSolverOperation mode="qr" coeffType="numeric" group="unary" />);
    expect(screen.getByText("実行すると結果がここに表示されます。")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "計算する" }));
    await screen.findByText(/^Q = /, { selector: "annotation" }, { timeout: 10000 });
    expect(screen.getByText(/^R = /, { selector: "annotation" }).textContent).toContain("1 & 0");
});
