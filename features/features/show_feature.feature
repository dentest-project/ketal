Feature: Show a feature
  People allowed to read a project read its features. Anyone may read the features of a public
  project.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Carol    |
    And Alice created the private project "Rocket"
    And Alice created the public project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "root of Shuttle" contains the folder "Docs"
    And "Docs" contains the feature "Launch"

  Scenario: Reading a new feature
    Given I am signed in as Bob
    When I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | title       | Sign up                                                    |
      | status      | draft                                                      |
      | folder      | Specs                                                      |
      | description | As an <actor>\nI want to <action>\nSo that <consequence> |
      | tags        | nothing                                                    |
      | issues      | nothing                                                    |
      | scenarios   | nothing                                                    |

  Scenario: People outside a private project cannot read its features
    Given I am signed in as Carol
    When I want to show the feature with:
      | feature | Sign up |
    Then it fails because I am not allowed to read the project

  Scenario: Anyone may read the features of a public project
    Given I am not signed in
    When I want to show the feature with:
      | feature | Launch |
    Then the answer contains:
      | title | Launch |
