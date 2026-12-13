Feature: Move a step in a scenario
  People allowed to write in a project move the steps of the scenarios of its draft features.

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
    And the scenario "Signing up" of "Sign up" uses the step "an account exists"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"

  Scenario: Moving a step
    Given I am signed in as Alice
    When I want to move the step in scenario with:
      | feature       | Sign up                          |
      | scenario step | And I am signed in as {username} |
      | position      | 0                                |
    Then the answer contains:
      | scenarios' steps | And I am signed in as {username}, Given an account exists |

  Scenario: A step moved past the end comes last
    Given I am signed in as Alice
    When I want to move the step in scenario with:
      | feature       | Sign up                 |
      | scenario step | Given an account exists |
      | position      | 5                       |
    Then the answer contains:
      | scenarios' steps | And I am signed in as {username}, Given an account exists |

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to move the step in scenario with:
      | feature       | Sign up                 |
      | scenario step | Given an account exists |
      | position      | 1                       |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to move the step in scenario with:
      | feature       | Sign up                 |
      | scenario step | Given an account exists |
      | position      | 1                       |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to move the step in scenario with:
      | feature       | Sign up                 |
      | scenario step | Given an account exists |
      | position      | 1                       |
    Then it fails because the project is archived
