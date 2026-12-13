Feature: Fill a table parameter
  People allowed to write in a project fill the table parameters of the steps of its draft
  features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the given step "an account exists"
    And the project "Rocket" has the when step "I open the dashboard"
    And the project "Rocket" has the then step "I see {message}"
    And the project "Rocket" has the given step "these people exist" with a table parameter
    And the scenario "Signing up" of "Sign up" uses the step "these people exist"
    And the scenario "Signing up" of "Sign up" uses the step "an account exists"

  Scenario: Filling a table parameter
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                      |
      | scenario step | Given these people exist     |
      | table         | username, role; alice, admin |
      | header row    | yes                          |
      | header column | no                           |
    Then the answer contains:
      | scenarios' steps' params                | username, role, alice, admin, nothing |
      | scenarios' steps' params' header row    | yes, nothing                          |
      | scenarios' steps' params' header column | no, nothing                           |

  Scenario: Only steps with a table parameter take one
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up               |
      | scenario step | And an account exists |
      | table         | username; alice       |
      | header row    | yes                   |
      | header column | no                    |
    Then it fails because the step parameter does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because the project is archived
