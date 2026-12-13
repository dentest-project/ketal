Feature: Pull features
  Members allowed to pull a project get its features written in Gherkin with their pull token,
  to use them in their code base. Draft features are left out.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And Charlie is a member of the project "Rocket" with the permissions write and pull
    And the project "Rocket" has the tag "smoke test" coloured "#ff0000"
    And "root of Rocket" contains the folder "Accounts"
    And "Accounts" contains the feature "Sign up"
    And "Accounts" contains the feature "Sign out"
    And "root of Rocket" contains the feature "Home"
    And "Sign up" has the scenario "Common"
    And the scenario "Common" of "Sign up" is the background
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the then step "I see {message}"
    And the project "Rocket" has the given step "these accounts exist" with a table parameter
    And the project "Rocket" has the then step "I receive the email" with a multiline parameter
    And the scenario "Common" of "Sign up" uses the step "these accounts exist"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And the scenario "Signing up" of "Sign up" uses the step "I see {message}"
    And the scenario "Signing up" of "Sign up" uses the step "I receive the email"

  Scenario: Pulling the features
    Given I am signed in as Bob
    When I want to tag the feature with:
      | feature | Sign up    |
      | tag     | smoke test |
    And I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | smoke test |
    And I want to fill the table parameter with:
      | feature       | Sign up                     |
      | scenario step | Given these accounts exist |
      | table         | name, role; Ada, admin      |
      | header row    | yes                         |
      | header column | no                          |
    And I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | <username>                         |
    And I want to fill the inline parameter with:
      | feature       | Sign up                |
      | scenario step | Then I see {message}   |
      | step part     | message                |
      | content       | Welcome                |
    And I want to write the multiline parameter with:
      | feature       | Sign up                 |
      | scenario step | And I receive the email  |
      | content       | Welcome aboard          |
    And I want to fill the examples with:
      | feature  | Sign up              |
      | scenario | Signing up           |
      | examples | username: alice, bob |
    And I want to mark the feature ready to dev with:
      | feature | Sign up |
    And I want to mark the feature ready to dev with:
      | feature | Home |
    And I want to reveal my pull token with:
      | project | Rocket |
    And I want to pull the features with:
      | pull token                | pull token 1 |
      | inline parameter wrapper  | "            |
    Then the answer lists:
      | display path           | path                      |
      | / / Accounts / Sign up | /accounts/sign-up.feature |
      | / / Home               | /home.feature             |
    And the feature of the listed item with the path "/accounts/sign-up.feature" reads:
      ```
      @smoketest
      Feature: Sign up
        As an <actor>
        I want to <action>
        So that <consequence>

        Background:
          Given these accounts exist
            | name | role  |
            | Ada  | admin |

        @smoketest
        Scenario outline: Signing up
          Given I am signed in as "<username>"
          Then I see "Welcome"
          And I receive the email
            """
            Welcome aboard
            """
          Examples:
            | username |
            | alice    |
            | bob      |

      ```

  Scenario: A wrong token pulls nothing
    When I want to pull the features with:
      | pull token | unknown token |
    Then it fails because the pull token is invalid

  Scenario: Members no longer allowed to pull cannot pull
    Given I am signed in as Charlie
    When I want to reveal my pull token with:
      | project | Rocket |
    And Alice wants to change the project member permissions with:
      | project     | Rocket |
      | user        | Charlie |
      | permissions | write   |
    And I want to pull the features with:
      | pull token | pull token 1 |
    Then it fails because I am not allowed to pull the project
