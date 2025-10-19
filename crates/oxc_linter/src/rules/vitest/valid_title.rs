use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
    AstNode,
};

fn valid_title_diagnostic(span: Span) -> OxcDiagnostic {
    // See <https://oxc.rs/docs/contribute/linter/adding-rules.html#diagnostics> for details
    OxcDiagnostic::warn("Should be an imperative statement about what is wrong")
        .with_help("Should be a command-like statement that tells the user how to fix the issue")
        .with_label(span)
}



#[derive(Debug, Default, Clone)]
pub struct ValidTitle;

// See <https://github.com/oxc-project/oxc/issues/6050> for documentation details.
declare_oxc_lint!(
    /// ### What it does
    ///
    /// Briefly describe the rule's purpose.
    ///
    /// ### Why is this bad?
    ///
    /// Explain why violating this rule is problematic.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// FIXME: Tests will fail if examples are missing or syntactically incorrect.
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// FIXME: Tests will fail if examples are missing or syntactically incorrect.
    /// ```
    ValidTitle,
    vitest,
    nursery, // TODO: change category to `correctness`, `suspicious`, `pedantic`, `perf`, `restriction`, or `style`
             // See <https://oxc.rs/docs/contribute/linter.html#rule-category> for details
    pending  // TODO: describe fix capabilities. Remove if no fix can be done,
             // keep at 'pending' if you think one could be added but don't know how.
             // Options are 'fix', 'fix_dangerous', 'suggestion', and 'conditional_fix_suggestion'
);

impl Rule for ValidTitle {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {

    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r#"describe("the correct way to properly handle all the things", () => {});"#, None, None),
(r#"test("that all is as it should be", () => {});"#, None, None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([        {          "ignoreTypeOfDescribeName": false,          "disallowedWords": ["incorrectly"],        },      ])), None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "disallowedWords": undefined }])), None),
("
			      function foo(){}
			      describe(foo, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      })
			     ", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      declare const outerName: string;
			      describe(outerName, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      })
			     ", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      declare const outerName: 'a';
			      describe(outerName, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      })
			     ", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      declare const outerName: `${'a'}`;
			      describe(outerName, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      })
			     ", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      class foo{}
			      describe(foo, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      })
			      ", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      type Func = (params: object) => void
			      const func: Func = (params) => console.log(params)
			      describe(func, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      });", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("
			      interface Func {
			        (params: object): void
			      }
			      const func: Func = (params) => console.log(params)
			      describe(func, () => {
			        test('item', () => {
			          expect(0).toBe(0)
			        })
			      });", None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
("it(foo, () => {});", Some(serde_json::json!([        {          "allowArguments": true,        },      ])), None),
("describe(bar, () => {});", Some(serde_json::json!([        {          "allowArguments": true,        },      ])), None),
("test(baz, () => {});", Some(serde_json::json!([        {          "allowArguments": true,        },      ])), None),
(r#"describe("the correct way to properly handle all the things", () => {});"#, None, None),
(r#"test("that all is as it should be", () => {});"#, None, None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "mustMatch": {} }])), None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "mustMatch": / /u.source }])), None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "mustMatch": [/ /u.source] }])), None),
(r#"it("correctly sets the value #unit", () => {});"#, Some(serde_json::json!([{ "mustMatch": /#(?:unit|integration|e2e)/u.source }])), None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "mustMatch": /^[^#]+$|(?:#(?:unit|e2e))/u.source }])), None),
(r#"it("correctly sets the value", () => {});"#, Some(serde_json::json!([{ "mustMatch": { "test": /#(?:unit|integration|e2e)/u.source } }])), None),
("describe('things to test', () => {
			      describe('unit tests #unit', () => {
			        it('is true', () => {
			       expect(true).toBe(true);
			        });
			      });
			
			      describe('e2e tests #e2e', () => {
			        it('is another test #jest4life', () => {});
			      });
			       });", Some(serde_json::json!([{ "mustMatch": { "test": /^[^#]+$|(?:#(?:unit|e2e))/u.source } }])), None),
(r#"it("is a string", () => {});"#, None, None),
(r#"it("is" + " a " + " string", () => {});"#, None, None),
(r#"it(1 + " + " + 1, () => {});"#, None, None),
(r#"test("is a string", () => {});"#, None, None),
(r#"xtest("is a string", () => {});"#, None, None),
("xtest(`${myFunc} is a string`, () => {});", None, None),
(r#"describe("is a string", () => {});"#, None, None),
(r#"describe.skip("is a string", () => {});"#, None, None),
("describe.skip(`${myFunc} is a string`, () => {});", None, None),
(r#"fdescribe("is a string", () => {});"#, None, None),
("describe(String(/.+/), () => {});", Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true }])), None),
("describe(myFunction, () => {});", Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true }])), None),
("xdescribe(skipFunction, () => {});", Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true, "disallowedWords": [] }])), None),
("describe()", None, None),
(r#"someFn("", function () {})"#, None, None),
(r#"describe("foo", function () {})"#, None, None),
(r#"describe("foo", function () { it("bar", function () {}) })"#, None, None),
(r#"test("foo", function () {})"#, None, None),
(r#"test.concurrent("foo", function () {})"#, None, None),
("test(`foo`, function () {})", None, None),
("test.concurrent(`foo`, function () {})", None, None),
("test(`${foo}`, function () {})", None, None),
("test.concurrent(`${foo}`, function () {})", None, None),
("it('foo', function () {})", None, None),
("it.each([])()", None, None),
("it.concurrent('foo', function () {})", None, None),
("xdescribe('foo', function () {})", None, None),
("xit('foo', function () {})", None, None),
("xtest('foo', function () {})", None, None),
("it()", None, None),
("it.concurrent()", None, None),
("describe()", None, None),
("it.each()()", None, None),
(r#"describe("foo", function () {})"#, None, None),
(r#"fdescribe("foo", function () {})"#, None, None),
(r#"xdescribe("foo", function () {})"#, None, None),
(r#"it("foo", function () {})"#, None, None),
(r#"it.concurrent("foo", function () {})"#, None, None),
(r#"fit("foo", function () {})"#, None, None),
(r#"fit.concurrent("foo", function () {})"#, None, None),
(r#"xit("foo", function () {})"#, None, None),
(r#"test("foo", function () {})"#, None, None),
(r#"test.concurrent("foo", function () {})"#, None, None),
(r#"xtest("foo", function () {})"#, None, None),
("xtest(`foo`, function () {})", None, None),
(r#"someFn("foo", function () {})"#, None, None),
("export const myTest = test.extend({
			      archive: []
			    })", None, None),
("
			        const it = test.extend({})
			        it('passes', () => {})
			      ", None, None),
("import { it } from 'vitest'
			
			        const test = it.extend({
			          fixture: [
			            async ({}, use) => {
			              setup()
			              await use()
			              teardown()
			            },
			            { auto: true }
			          ],
			        })
			
			        test('passes', () => {})
			      ", None, None)
    ];

    let fail = vec![
        (r#"test("the correct way to properly handle all things", () => {});"#, Some(serde_json::json!([{ "disallowedWords": ["correct", "properly", "all"] }])), None),
(r#"test("the correct way to properly handle all things", () => {});"#, Some(serde_json::json!([{ "disallowedWords": ["correct", "properly", "all"] }])), Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
(r#"describe("the correct way to do things", function () {})"#, Some(serde_json::json!([{ "disallowedWords": ["correct"] }])), None),
(r#"it("has ALL the things", () => {})"#, Some(serde_json::json!([{ "disallowedWords": ["all"] }])), None),
(r#"xdescribe("every single one of them", function () {})"#, Some(serde_json::json!([{ "disallowedWords": ["every"] }])), None),
("describe('Very Descriptive Title Goes Here', function () {})", Some(serde_json::json!([{ "disallowedWords": ["descriptive"] }])), None),
("test(`that the value is set properly`, function () {})", Some(serde_json::json!([{ "disallowedWords": ["properly"] }])), None),
("import { test } from './test-extend'
			      test('the correct way to properly handle all things', () => {})
			      ", Some(serde_json::json!([{ "disallowedWords": ["correct"] }])), Some(serde_json::json!({ "settings": {        "vitest": {          "vitestImports": ["./test-extend"],        },      } }))),
("import { test } from '@/tests/fixtures'
			      test('the correct way to properly handle all things', () => {})
			      ", Some(serde_json::json!([{ "disallowedWords": ["correct"] }])), Some(serde_json::json!({ "settings": {        "vitest": {          "vitestImports": ["@/tests/fixtures"],        },      } }))),
("import { test } from '@/tests/fixtures'
			      test('the correct way to properly handle all things', () => {})
			      ", Some(serde_json::json!([{ "disallowedWords": ["correct"] }])), Some(serde_json::json!({ "settings": {        "vitest": {          "vitestImports": [/\/fixtures$/],        },      } }))),
("test(bar, () => {});", Some(serde_json::json!([{ "allowArguments": false }])), None),
("
			     describe('things to test', () => {
			      describe('unit tests #unit', () => {
			        it('is true', () => {
			       expect(true).toBe(true);
			        });
			      });
			
			      describe('e2e tests #e4e', () => {
			        it('is another test #e2e #vitest4life', () => {});
			      });
			       });", Some(serde_json::json!([        {          "mustNotMatch": /(?:#(?!unit|e2e))\w+/u.source,          "mustMatch": /^[^#]+$|(?:#(?:unit|e2e))/u.source,        },      ])), None),
(" describe('things to test', () => {
			      describe('unit tests #unit', () => {
			        it('is true', () => {
			       expect(true).toBe(true);
			        });
			      });
			
			      describe('e2e tests #e4e', () => {
			        it('is another test #e2e #vitest4life', () => {});
			      });
			       });", Some(serde_json::json!([        {          "mustNotMatch": [            /(?:#(?!unit|e2e))\w+/u.source,            "Please include "#unit" or "#e2e" in titles",          ],          "mustMatch": [            /^[^#]+$|(?:#(?:unit|e2e))/u.source,            "Please include "#unit" or "#e2e" in titles",          ],        },      ])), None),
(r#"test("the correct way to properly handle all things", () => {});"#, Some(serde_json::json!([{ "mustMatch": /#(?:unit|integration|e2e)/u.source }])), None),
(r#"describe.skip("the test", () => {});"#, Some(serde_json::json!([        { "mustMatch": { "describe": /#(?:unit|integration|e2e)/u.source } },      ])), None),
("it.each([])(1, () => {});", None, None),
("it.skip.each([])(1, () => {});", None, None),
("it.skip.each``(1, () => {});", None, None),
("it(123, () => {});", None, None),
("it.concurrent(123, () => {});", None, None),
("it(1 + 2 + 3, () => {});", None, None),
(r#"describe("", function () {})"#, None, None),
("
			       describe('foo', () => {
			      it('', () => {});
			       });
			     ", None, None),
(r#"it("", function () {})"#, None, None),
(r#"it("", function () {})"#, None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
(r#"it.concurrent("", function () {})"#, None, None),
(r#"test("", function () {})"#, None, None),
(r#"test.concurrent("", function () {})"#, None, None),
("test.concurrent(``, function () {})", None, None),
("xdescribe('', () => {})", None, None),
(r#"describe(" foo", function () {})"#, None, None),
(r#"describe.each()(" foo", function () {})"#, None, None),
(r#"describe.only.each()(" foo", function () {})"#, None, None),
(r#"describe(" foo foe fum", function () {})"#, None, None),
(r#"describe("foo foe fum ", function () {})"#, None, None),
(r#"describe("foo foe fum ", function () {})"#, None, Some(serde_json::json!({ "settings": { "vitest": { "typecheck": true } } }))),
(r#"it.skip(" foo", function () {})"#, None, None),
(r#"fit("foo ", function () {})"#, None, None),
(r#"it.skip("foo ", function () {})"#, None, None)
    ];

    let fix = vec![
        (r#"describe(" foo", function () {})"#, r#"describe("foo", function () {})"#, None),
(r#"describe.each()(" foo", function () {})"#, r#"describe.each()("foo", function () {})"#, None),
(r#"describe.only.each()(" foo", function () {})"#, r#"describe.only.each()("foo", function () {})"#, None),
(r#"describe(" foo foe fum", function () {})"#, r#"describe("foo foe fum", function () {})"#, None),
(r#"describe("foo foe fum ", function () {})"#, r#"describe("foo foe fum", function () {})"#, None),
(r#"describe("foo foe fum ", function () {})"#, r#"describe("foo foe fum", function () {})"#, None),
(r#"it.skip(" foo", function () {})"#, r#"it.skip("foo", function () {})"#, None),
(r#"fit("foo ", function () {})"#, r#"fit("foo", function () {})"#, None),
(r#"it.skip("foo ", function () {})"#, r#"it.skip("foo", function () {})"#, None)
    ];
    Tester::new(ValidTitle::NAME, ValidTitle::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
